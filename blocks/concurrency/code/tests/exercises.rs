//! Tests of the exercises. They are ignored until you solve them: `cargo test -p concurrency -- --ignored`.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

use concurrency::{HitCounter, collect_until, parallel_map, parallel_sum, run_jobs, within};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep};
use tokio_util::sync::CancellationToken;

/// Remembers which threads did the work.
#[derive(Default)]
struct Threads(Mutex<HashSet<ThreadId>>);

impl Threads {
    fn note(&self) {
        self.0.lock().unwrap().insert(thread::current().id());
    }

    fn check(&self, most: usize) {
        let seen = self.0.lock().unwrap();
        assert!(
            !seen.contains(&thread::current().id()),
            "the work belongs into threads of its own"
        );
        assert!(
            (2..=most).contains(&seen.len()),
            "{} threads worked, expected 2 to {most}",
            seen.len()
        );
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_1_parallel_sum() {
    let values: Vec<u64> = (1..=1000).collect();
    let threads = Threads::default();
    let cost = |value| {
        threads.note();
        value * 2
    };
    assert_eq!(parallel_sum(&values, 7, cost), 1_001_000);
    threads.check(7);
    assert_eq!(parallel_sum(&values, 1, |value| value), 500_500);
    assert_eq!(parallel_sum(&[5], 8, |value| value), 5);
    assert_eq!(parallel_sum(&[], 4, |value| value), 0);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_parallel_map() {
    let values: Vec<u64> = (0..100).collect();
    let expected: Vec<u64> = values.iter().map(|v| v * v).collect();
    let threads = Threads::default();
    let work = |value| {
        threads.note();
        value * value
    };
    assert_eq!(parallel_map(&values, 4, work), expected);
    threads.check(4);
    assert_eq!(parallel_map(&values, 1, |value| value * value), expected);
    assert_eq!(parallel_map(&[3], 16, |value| value + 1), [4]);
    assert_eq!(parallel_map(&[], 2, |value| value), Vec::<u64>::new());
}

#[test]
#[ignore = "exercise"]
fn exercise_3_hit() {
    let counter = HitCounter::default();
    assert_eq!(counter.hit("a"), 1);
    assert_eq!(counter.hit("a"), 2);
    assert_eq!(counter.hit("b"), 1);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_total() {
    let counter = Arc::new(HitCounter::default());
    assert_eq!(counter.total(), 0);
    thread::scope(|scope| {
        for id in 0..8 {
            let counter = Arc::clone(&counter);
            scope.spawn(move || {
                for _ in 0..100 {
                    counter.hit(if id % 2 == 0 { "even" } else { "odd" });
                }
            });
        }
    });
    assert_eq!(counter.total(), 800);
}

#[tokio::test(start_paused = true)]
#[ignore = "exercise"]
async fn exercise_5_run_jobs() {
    let start = Instant::now();
    assert_eq!(run_jobs(&[300, 100, 200]).await, [100, 200, 300]);
    assert_eq!(start.elapsed(), Duration::from_millis(300));
    assert_eq!(run_jobs(&[]).await, Vec::<u64>::new());
}

#[tokio::test(start_paused = true)]
#[ignore = "exercise"]
async fn exercise_6_within() {
    let quick = async {
        sleep(Duration::from_millis(10)).await;
        7
    };
    assert_eq!(within(quick, Duration::from_secs(1)).await, Some(7));
    let slow = sleep(Duration::from_secs(10));
    assert_eq!(within(slow, Duration::from_millis(1)).await, None);
}

#[tokio::test(start_paused = true)]
#[ignore = "exercise"]
async fn exercise_7_collect_until() {
    let (sender, receiver) = mpsc::channel(8);
    let producer = tokio::spawn(async move {
        for value in 1..=3 {
            sender.send(value).await.ok();
        }
    });
    assert_eq!(
        collect_until(receiver, CancellationToken::new()).await,
        [1, 2, 3]
    );
    producer.await.unwrap();

    // The sender stays alive, so only the token can end the call.
    let (sender, receiver) = mpsc::channel(8);
    let stop = CancellationToken::new();
    let trigger = stop.clone();
    let driver = tokio::spawn(async move {
        sender.send(4).await.ok();
        sleep(Duration::from_millis(50)).await;
        trigger.cancel();
        sleep(Duration::from_secs(1)).await;
        drop(sender);
    });
    let start = Instant::now();
    assert_eq!(collect_until(receiver, stop).await, [4]);
    assert_eq!(start.elapsed(), Duration::from_millis(50));
    driver.abort();
}
