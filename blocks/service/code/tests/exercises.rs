//! Tests of the exercises. They are ignored until you solve them: `cargo test -p service -- --ignored`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use service::{Config, ConfigError, Metrics, Queue, TopicError, clean_topic, drain};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep};

#[test]
#[ignore = "exercise"]
fn exercise_1_config() {
    let defaults = Config::from_lookup(|_| None).unwrap();
    assert_eq!(defaults.max_queue, 100);
    assert_eq!(defaults.timeout, Duration::from_secs(2));
    let set = Config::from_lookup(|name| match name {
        "TICKET_QUEUE__MAX_QUEUE" => Some("7".into()),
        "TICKET_QUEUE__TIMEOUT_MS" => Some("50".into()),
        _ => None,
    })
    .unwrap();
    assert_eq!(set.max_queue, 7);
    assert_eq!(set.timeout, Duration::from_millis(50));
    for (variable, value) in [
        ("TICKET_QUEUE__MAX_QUEUE", "0"),
        ("TICKET_QUEUE__MAX_QUEUE", "10001"),
        ("TICKET_QUEUE__MAX_QUEUE", "x"),
        ("TICKET_QUEUE__TIMEOUT_MS", "0"),
        ("TICKET_QUEUE__TIMEOUT_MS", "-5"),
    ] {
        let result = Config::from_lookup(|name| (name == variable).then(|| value.into()));
        assert_eq!(
            result,
            Err(ConfigError { name: variable }),
            "{variable}={value}"
        );
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_clean_topic() {
    assert_eq!(clean_topic("  printer  "), Ok("printer"));
    let longest = "ї".repeat(80);
    assert_eq!(clean_topic(&longest), Ok(longest.as_str()));
    assert_eq!(clean_topic("   "), Err(TopicError::Empty));
    assert_eq!(clean_topic(&"a".repeat(81)), Err(TopicError::TooLong));
    assert_eq!(clean_topic("a\nb"), Err(TopicError::Control));
}

#[test]
#[ignore = "exercise"]
fn exercise_3_issue() {
    let mut queue = Queue::new(2);
    assert_eq!(queue.issue("a"), Some(1));
    assert_eq!(queue.issue("b"), Some(2));
    assert_eq!(queue.issue("c"), None);
    assert_eq!(queue.waiting.len(), 2);
    queue.waiting.clear();
    assert_eq!(queue.issue("d"), Some(3), "numbers are never reused");
}

#[test]
#[ignore = "exercise"]
fn exercise_4_take_next() {
    let mut queue = Queue::new(5);
    queue.waiting.push_back((1, "a".into()));
    queue.waiting.push_back((2, "b".into()));
    assert_eq!(queue.take_next(), Some((1, "a".into())));
    assert_eq!(queue.take_next(), Some((2, "b".into())));
    assert_eq!(queue.take_next(), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_record() {
    let metrics = Metrics::default();
    for status in [200, 404, 500, 503, 599, 600] {
        metrics.record(status);
    }
    assert_eq!(metrics.requests.load(Ordering::Relaxed), 6);
    assert_eq!(metrics.server_errors.load(Ordering::Relaxed), 3);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_render() {
    let metrics = Metrics::default();
    metrics.requests.store(3, Ordering::Relaxed);
    metrics.server_errors.store(1, Ordering::Relaxed);
    assert_eq!(
        metrics.render(),
        "requests_total 3\nserver_errors_total 1\n"
    );
}

#[tokio::test(start_paused = true)]
#[ignore = "exercise"]
async fn exercise_7_drain() {
    let mut tasks = JoinSet::new();
    tasks.spawn(sleep(Duration::from_millis(10)));
    tasks.spawn(sleep(Duration::from_millis(30)));
    let start = Instant::now();
    assert!(drain(tasks, Duration::from_secs(5)).await);
    assert_eq!(start.elapsed(), Duration::from_millis(30));
    assert!(drain(JoinSet::new(), Duration::from_secs(1)).await);

    let finished = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&finished);
    let mut tasks = JoinSet::new();
    tasks.spawn(async move {
        sleep(Duration::from_secs(60)).await;
        flag.store(true, Ordering::SeqCst);
    });
    let start = Instant::now();
    assert!(!drain(tasks, Duration::from_millis(100)).await);
    assert_eq!(start.elapsed(), Duration::from_millis(100));
    sleep(Duration::from_secs(120)).await;
    assert!(
        !finished.load(Ordering::SeqCst),
        "the slow task was aborted"
    );
}
