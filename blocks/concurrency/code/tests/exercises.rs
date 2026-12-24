//! Tests of the exercises. They are ignored until you solve them: `cargo test -p concurrency -- --ignored`.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use concurrency::{HitCounter, collect_until, parallel_squares, parallel_sum, run_jobs, within};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep};
use tokio_util::sync::CancellationToken;

#[test]
#[ignore = "exercise"]
fn exercise_1_parallel_sum() {
    let values: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum(&values, 1), 500_500);
    assert_eq!(parallel_sum(&values, 7), 500_500);
    assert_eq!(parallel_sum(&[5], 8), 5);
    assert_eq!(parallel_sum(&[], 4), 0);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_parallel_squares() {
    let values: Vec<u64> = (0..100).collect();
    let expected: Vec<u64> = values.iter().map(|v| v * v).collect();
    assert_eq!(parallel_squares(&values, 4), expected);
    assert_eq!(parallel_squares(&values, 1), expected);
    assert_eq!(parallel_squares(&[3], 16), [9]);
    assert_eq!(parallel_squares(&[], 2), Vec::<u64>::new());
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
