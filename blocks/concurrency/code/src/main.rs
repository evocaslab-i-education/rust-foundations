//! Examples of the concurrency block: run them with `cargo run -p concurrency`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::thread;
use std::time::Duration;

use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

/// A spawned thread may outlive the caller, so it takes its data with `move`.
fn sum_in_a_thread(values: Vec<u64>) -> u64 {
    let handle = thread::spawn(move || values.iter().sum::<u64>());
    // `join` fails only when the thread panicked.
    handle.join().unwrap_or(0)
}

/// Scoped threads may borrow local data: the scope waits for them.
fn longest_two_ways(words: &[&str]) -> (usize, usize) {
    thread::scope(|scope| {
        let bytes = scope.spawn(|| words.iter().map(|w| w.len()).max().unwrap_or(0));
        let chars = scope.spawn(|| words.iter().map(|w| w.chars().count()).max().unwrap_or(0));
        (bytes.join().unwrap_or(0), chars.join().unwrap_or(0))
    })
}

/// Producers send into a channel; the receiver ends when every sender is gone.
fn collect_from_producers() -> Vec<u32> {
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for id in 0..3 {
            let sender = sender.clone();
            scope.spawn(move || sender.send(id * 10));
        }
    });
    drop(sender);
    let mut got: Vec<u32> = receiver.iter().collect();
    got.sort_unstable();
    got
}

/// `Arc` shares ownership between threads, `Mutex` lets one of them change the value at a time.
fn shared_total(threads: u64) -> u64 {
    let total = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (1..=threads)
        .map(|n| {
            let total = Arc::clone(&total);
            thread::spawn(move || {
                *total.lock().unwrap_or_else(PoisonError::into_inner) += n;
            })
        })
        .collect();
    for handle in handles {
        let _ = handle.join();
    }
    *total.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An atomic counter needs no lock.
fn count_events(threads: u64, each: u64) -> u64 {
    let counter = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                for _ in 0..each {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    counter.load(Ordering::Relaxed)
}

/// Many readers or one writer.
fn read_and_write() -> (usize, usize) {
    let names = RwLock::new(vec!["Ada"]);
    let before = names.read().unwrap_or_else(PoisonError::into_inner).len();
    names
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .push("Alan");
    let after = names.read().unwrap_or_else(PoisonError::into_inner).len();
    (before, after)
}

/// An `async fn` does nothing until it is awaited.
async fn job(id: u32, millis: u64) -> u32 {
    sleep(Duration::from_millis(millis)).await;
    id
}

/// Spawned tasks run concurrently; `JoinSet` yields them as they finish.
async fn finishing_order() -> Vec<u32> {
    let mut set = JoinSet::new();
    for (id, millis) in [(1, 30), (2, 10), (3, 20)] {
        set.spawn(job(id, millis));
    }
    let mut order = Vec::new();
    while let Some(result) = set.join_next().await {
        if let Ok(id) = result {
            order.push(id);
        }
    }
    order
}

/// The first branch to finish wins; the others are dropped, which cancels them.
async fn race() -> &'static str {
    tokio::select! {
        _ = job(1, 10) => "fast",
        _ = job(2, 500) => "slow",
    }
}

/// `timeout` drops the future when the time is over.
async fn too_slow() -> bool {
    timeout(Duration::from_millis(10), job(1, 1_000))
        .await
        .is_err()
}

/// A token asks a task to stop; the task decides where it is safe to do so.
async fn stop_a_worker() -> u32 {
    let token = CancellationToken::new();
    let child = token.clone();
    let worker = tokio::spawn(async move {
        let mut rounds = 0;
        loop {
            tokio::select! {
                () = child.cancelled() => return rounds,
                () = sleep(Duration::from_millis(5)) => rounds += 1,
            }
        }
    });
    sleep(Duration::from_millis(52)).await;
    token.cancel();
    worker.await.unwrap_or(0)
}

/// CPU-heavy or blocking work goes to the blocking pool, not onto a runtime thread.
async fn heavy_sum(limit: u64) -> u64 {
    tokio::task::spawn_blocking(move || (1..=limit).sum())
        .await
        .unwrap_or(0)
}

#[tokio::main]
async fn main() {
    println!("in a thread: {}", sum_in_a_thread(vec![1, 2, 3]));
    println!("longest (bytes, chars): {:?}", longest_two_ways(&["кіт"]));
    println!("from producers: {:?}", collect_from_producers());
    println!("shared total: {}", shared_total(4));
    println!("events: {}", count_events(4, 1_000));
    println!("read and write: {:?}", read_and_write());
    println!("finishing order: {:?}", finishing_order().await);
    println!("race: {}", race().await);
    println!("too slow: {}", too_slow().await);
    println!("worker rounds: {}", stop_a_worker().await);
    println!("heavy sum: {}", heavy_sum(1_000_000).await);
}

#[cfg(test)]
mod tests {
    use super::{
        collect_from_producers, count_events, finishing_order, heavy_sum, longest_two_ways, race,
        read_and_write, shared_total, stop_a_worker, sum_in_a_thread, too_slow,
    };

    #[test]
    fn threads_return_their_results() {
        assert_eq!(sum_in_a_thread(vec![1, 2, 3]), 6);
        assert_eq!(longest_two_ways(&["кіт", "on"]), (6, 3));
    }

    #[test]
    fn channel_gets_everything() {
        assert_eq!(collect_from_producers(), [0, 10, 20]);
    }

    #[test]
    fn locks_and_atomics_lose_nothing() {
        assert_eq!(shared_total(10), 55);
        assert_eq!(count_events(4, 500), 2_000);
        assert_eq!(read_and_write(), (1, 2));
    }

    // `start_paused` uses a virtual clock: sleeps take no real time.
    #[tokio::test(start_paused = true)]
    async fn tasks_finish_by_delay() {
        assert_eq!(finishing_order().await, [2, 3, 1]);
        assert_eq!(race().await, "fast");
        assert!(too_slow().await);
    }

    #[tokio::test(start_paused = true)]
    async fn the_worker_stops_when_asked() {
        assert_eq!(stop_a_worker().await, 10);
    }

    #[tokio::test]
    async fn blocking_work_returns() {
        assert_eq!(heavy_sum(100).await, 5050);
    }
}
