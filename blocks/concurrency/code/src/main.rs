//! Ask many meters at the same time: with threads, then with tasks.
//!
//! Run it with `cargo run -p concurrency -- one-by-one | threads | tasks | district | watch`.

mod meters;

use std::env;
use std::process::ExitCode;
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

use meters::{Meter, ask, ask_async, district, house, silent};

/// How long we wait for one meter.
const LIMIT: Duration = Duration::from_millis(500);

/// One after the other: the times add up.
fn one_by_one(meters: &[Meter]) -> Vec<(String, u32)> {
    meters
        .iter()
        .map(|meter| (meter.name.clone(), ask(meter)))
        .collect()
}

/// How many meters are being asked now, and the most there ever were.
#[derive(Default)]
struct Busy {
    now: u32,
    most: u32,
}

/// One thread for each meter. The answers come in the order in which they are ready.
fn with_threads(meters: &[Meter]) -> (Vec<(String, u32)>, u32) {
    let busy = Mutex::new(Busy::default());
    let (sender, receiver) = mpsc::channel();
    let mut answers = Vec::new();
    thread::scope(|scope| {
        for meter in meters {
            let sender = sender.clone();
            let busy = &busy;
            scope.spawn(move || {
                change(busy, |busy| {
                    busy.now += 1;
                    busy.most = busy.most.max(busy.now);
                });
                let value = ask(meter);
                change(busy, |busy| busy.now -= 1);
                let _ = sender.send((meter.name.clone(), value));
            });
        }
        drop(sender);
        for answer in receiver {
            answers.push(answer);
        }
    });
    let most = busy
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner)
        .most;
    (answers, most)
}

/// Lock, change, unlock: the guard goes away at the end of this function.
fn change(busy: &Mutex<Busy>, how: impl FnOnce(&mut Busy)) {
    let mut guard = busy.lock().unwrap_or_else(PoisonError::into_inner);
    how(&mut guard);
}

/// One task for each meter. `None` is a meter that did not answer within `limit`.
async fn with_tasks(meters: Vec<Meter>, limit: Duration) -> Vec<(String, Option<u32>)> {
    let mut set = JoinSet::new();
    for meter in meters {
        set.spawn(async move {
            let value = timeout(limit, ask_async(&meter)).await.ok();
            (meter.name, value)
        });
    }
    let mut answers = Vec::new();
    while let Some(done) = set.join_next().await {
        match done {
            Ok(answer) => answers.push(answer),
            Err(error) => eprintln!("a task failed: {error}"),
        }
    }
    answers
}

/// Ask all meters again and again until `stop`. Returns how many rounds were finished.
async fn watch(meters: Vec<Meter>, pause: Duration, stop: CancellationToken) -> u32 {
    let mut rounds = 0;
    loop {
        let answers = with_tasks(meters.clone(), LIMIT).await;
        rounds += 1;
        println!("round {rounds}: {} answers", answers.len());
        tokio::select! {
            () = stop.cancelled() => return rounds,
            () = sleep(pause) => {}
        }
    }
}

/// Watch the house until Ctrl+C.
async fn watch_until_ctrl_c() {
    let stop = CancellationToken::new();
    let watcher = tokio::spawn(watch(house(), Duration::from_secs(1), stop.clone()));
    if let Err(error) = tokio::signal::ctrl_c().await {
        eprintln!("cannot wait for Ctrl+C: {error}");
    }
    println!("stopping after this round");
    stop.cancel();
    match watcher.await {
        Ok(rounds) => println!("finished: {rounds} rounds, none cut short"),
        Err(error) => eprintln!("the watcher failed: {error}"),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_default();
    let start = Instant::now();
    match command.as_str() {
        "one-by-one" => {
            for (name, value) in one_by_one(&house()) {
                println!("{name}: {value}");
            }
        }
        "threads" => {
            let (answers, most) = with_threads(&house());
            for (name, value) in answers {
                println!("{name}: {value}");
            }
            println!("at most {most} at once");
        }
        "tasks" => {
            let mut meters = house();
            meters.push(silent());
            for (name, value) in with_tasks(meters, LIMIT).await {
                match value {
                    Some(value) => println!("{name}: {value}"),
                    None => println!("{name}: no answer"),
                }
            }
        }
        "district" => {
            let answers = with_tasks(district(1000), LIMIT).await;
            let silent = answers.iter().filter(|(_, value)| value.is_none()).count();
            println!("{} meters asked, {silent} silent", answers.len());
        }
        "watch" => watch_until_ctrl_c().await,
        _ => {
            eprintln!("error: usage: one-by-one | threads | tasks | district | watch");
            return ExitCode::from(2);
        }
    }
    println!("{} ms", start.elapsed().as_millis());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::time::{Instant, sleep};
    use tokio_util::sync::CancellationToken;

    use super::meters::{district, house, silent};
    use super::{LIMIT, one_by_one, watch, with_tasks, with_threads};

    #[test]
    fn threads_answer_in_the_order_of_their_delays() {
        let (answers, most) = with_threads(&house());
        let names: Vec<&str> = answers.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["bath", "garage", "kitchen", "cellar"]);
        assert_eq!(most, 4);
    }

    #[test]
    fn both_ways_give_the_same_answers() {
        let mut one = one_by_one(&house());
        let (mut other, _) = with_threads(&house());
        one.sort();
        other.sort();
        assert_eq!(one, other);
    }

    // `start_paused` gives the test a clock of its own: nobody really waits.
    #[tokio::test(start_paused = true)]
    async fn a_silent_meter_costs_only_the_limit() {
        let start = Instant::now();
        let mut meters = house();
        meters.push(silent());
        let answers = with_tasks(meters, LIMIT).await;
        assert_eq!(start.elapsed(), LIMIT);
        assert_eq!(answers.len(), 5);
        assert_eq!(answers[4], ("garden".to_string(), None));
    }

    #[tokio::test(start_paused = true)]
    async fn a_district_takes_as_long_as_one_meter() {
        let start = Instant::now();
        assert_eq!(with_tasks(district(1000), LIMIT).await.len(), 1000);
        assert_eq!(start.elapsed(), Duration::from_millis(200));
    }

    #[tokio::test(start_paused = true)]
    async fn stopping_does_not_cut_a_round_short() {
        let stop = CancellationToken::new();
        let start = Instant::now();
        let watcher = tokio::spawn(watch(house(), Duration::from_secs(1), stop.clone()));
        // The second round runs from 1400 to 1800 ms.
        sleep(Duration::from_millis(1500)).await;
        stop.cancel();
        assert_eq!(watcher.await.expect("no panic"), 2);
        assert_eq!(start.elapsed(), Duration::from_millis(1800));
    }
}
