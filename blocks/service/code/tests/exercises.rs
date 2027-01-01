//! Tests of the exercises. They are ignored until you solve them: `cargo test -p service -- --ignored`.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use service::{
    Check, Config, ConfigError, Health, Metrics, Queue, TopicError, clean_topic, drain,
    health_status,
};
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
    assert_eq!(clean_topic("a\tb"), Err(TopicError::Control));
    // Trim first: what is only space, a tab or a newline is empty, and does not count at the ends.
    assert_eq!(clean_topic("\n\t"), Err(TopicError::Empty));
    assert_eq!(clean_topic(&format!("  {longest}\n")), Ok(longest.as_str()));
    // Too long is found before the control character.
    let both = format!("{}\n{}", "a".repeat(40), "b".repeat(41));
    assert_eq!(clean_topic(&both), Err(TopicError::TooLong));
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
    assert_eq!(queue.issue("e"), Some(4));
    let waiting = [(3, "d".to_string()), (4, "e".to_string())];
    assert_eq!(queue.waiting, waiting, "the oldest ticket comes first");
}

#[test]
#[ignore = "exercise"]
fn exercise_4_health_status() {
    let good = Health {
        stopping: false,
        database_answers: true,
        queue_is_full: false,
    };
    assert_eq!(health_status(Check::Live, good), 200);
    assert_eq!(health_status(Check::Ready, good), 200);
    for bad in [
        Health {
            stopping: true,
            ..good
        },
        Health {
            database_answers: false,
            ..good
        },
        Health {
            queue_is_full: true,
            ..good
        },
    ] {
        assert_eq!(health_status(Check::Ready, bad), 503, "{bad:?}");
        assert_eq!(
            health_status(Check::Live, bad),
            200,
            "a restart does not help: {bad:?}"
        );
    }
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

    let metrics = Metrics::default();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..50_000 {
                    metrics.record(500);
                }
            });
        }
    });
    let counted = metrics.requests.load(Ordering::Relaxed);
    assert_eq!(counted, 200_000, "requests got lost between threads");
    assert_eq!(metrics.server_errors.load(Ordering::Relaxed), 200_000);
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
    assert_eq!(
        Arc::strong_count(&finished),
        1,
        "no task may still be running after the call"
    );
    sleep(Duration::from_secs(120)).await;
    assert!(
        !finished.load(Ordering::SeqCst),
        "the slow task was aborted"
    );
}
