//! Tests of the exercises. They are ignored until you solve them:
//! `cargo test -p real-users -- --ignored`.

use std::cell::Cell;
use std::sync::Barrier;
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use real_users::{
    ApiKey, Book, CallError, DEFAULT_LIMIT, ID_HEADER, Journal, MAX_LIMIT, NewReading, Page,
    Policy, Reading, Recorded, Settings, backoff, call_with_retry, choose_id, page_after,
    page_limit, router,
};
use tokio::time::{Instant, sleep};
use tower::ServiceExt;

#[test]
#[ignore = "exercise"]
fn exercise_1_a_secret_does_not_print() {
    // Made up, and with letters that are in no other part of the printed settings.
    let key = "zzzz-qqqq-jjjj";
    let settings = Settings {
        address: "127.0.0.1:3000".to_owned(),
        key: ApiKey::new(key),
    };
    assert_eq!(format!("{:?}", settings.key), "ApiKey(..)");
    assert_eq!(format!("{:#?}", settings.key), "ApiKey(..)");
    for shown in [format!("{settings:?}"), format!("{settings:#?}")] {
        assert!(shown.contains("127.0.0.1:3000"), "{shown}");
        assert!(shown.contains("ApiKey(..)"), "{shown}");
        for start in 0..=key.len() - 3 {
            let part = &key[start..start + 3];
            assert!(!shown.contains(part), "a part of the key is in: {shown}");
        }
        assert!(!shown.contains("14"), "the length is in: {shown}");
    }
    assert_eq!(settings.key.expose(), key);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_only_a_tidy_id_is_taken() {
    let fresh = || "new".to_owned();
    assert_eq!(choose_id(Some("A-7_b"), || panic!("not needed")), "A-7_b");
    let longest = "a".repeat(64);
    assert_eq!(choose_id(Some(&longest), fresh), longest);
    assert_eq!(choose_id(None, fresh), "new");
    assert_eq!(choose_id(Some(""), fresh), "new");
    assert_eq!(choose_id(Some(&"a".repeat(65)), fresh), "new");
    // Each of these can fake a line or a field of the log.
    for bad in ["a b", "a\nid=other", "a status=200", "a=b", "ї"] {
        assert_eq!(choose_id(Some(bad), fresh), "new", "{bad:?}");
    }
}

/// The id header of the answer to one request.
async fn get(journal: &Journal, path: &str, id: Option<&str>) -> String {
    let mut request = Request::builder().uri(path);
    if let Some(id) = id {
        request = request.header(ID_HEADER, id);
    }
    let answer = router(journal.clone())
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    answer.headers()[ID_HEADER].to_str().unwrap().to_owned()
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_3_one_id_in_log_and_answer() {
    let journal = Journal::default();
    assert_eq!(
        get(&journal, "/readings", Some("from-client")).await,
        "from-client"
    );
    let failed = get(&journal, "/broken", None).await;
    let refused = get(&journal, "/readings", Some("bad id")).await;
    assert_ne!(refused, "bad id");
    assert_ne!(failed, refused, "each request has its own id");
    assert_eq!(
        journal.lines(),
        [
            "id=from-client status=200".to_owned(),
            format!("id={failed} status=500"),
            format!("id={refused} status=200"),
        ]
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_4_the_client_cannot_exceed_the_limit() {
    assert_eq!(page_limit(None), DEFAULT_LIMIT);
    assert_eq!(page_limit(Some(7)), 7);
    assert_eq!(page_limit(Some(0)), 1);
    assert_eq!(page_limit(Some(MAX_LIMIT)), MAX_LIMIT);
    assert_eq!(page_limit(Some(MAX_LIMIT + 1)), MAX_LIMIT);
    assert_eq!(page_limit(Some(usize::MAX)), MAX_LIMIT);
}

fn readings(ids: &[u64]) -> Vec<Reading> {
    ids.iter().map(|&id| Reading { id, kwh: 5 }).collect()
}

fn ids(page: &Page) -> Vec<u64> {
    page.items.iter().map(|reading| reading.id).collect()
}

#[test]
#[ignore = "exercise"]
fn exercise_5_pages_follow_a_cursor() {
    let all = readings(&[1, 2, 3, 4]);
    let first = page_after(&all, None, 2);
    assert_eq!((ids(&first), first.next), (vec![1, 2], Some(2)));
    // Reading 1 is deleted between two requests: nothing may be skipped.
    let changed = readings(&[2, 3, 4]);
    let second = page_after(&changed, first.next, 2);
    assert_eq!(ids(&second), [3, 4]);
    assert_eq!(second.next, None, "a full last page has no next one");
    assert_eq!(ids(&page_after(&all, Some(4), 2)), Vec::<u64>::new());
    assert_eq!(page_after(&[], None, 2).next, None);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_waits_grow_up_to_the_cap() {
    let base = Duration::from_millis(100);
    let cap = Duration::from_secs(2);
    assert_eq!(backoff(0, base, cap, 1.0), base);
    assert_eq!(backoff(3, base, cap, 1.0), Duration::from_millis(800));
    assert_eq!(backoff(3, base, cap, 0.5), Duration::from_millis(400));
    assert_eq!(backoff(10, base, cap, 1.0), cap);
    assert_eq!(backoff(10, base, cap, 0.0), Duration::ZERO);
    assert_eq!(backoff(u32::MAX, base, cap, 1.0), cap);
}

const POLICY: Policy = Policy {
    attempts: 3,
    time_limit: Duration::from_secs(1),
    base: Duration::from_millis(100),
    cap: Duration::from_secs(5),
};

/// Run the retry against a service that gives `answers` in turn: the result, the number of calls
/// and the time it took. `None` is a service that does not answer.
async fn run(answers: &[Option<Result<u32, CallError>>]) -> (Result<u32, CallError>, usize, u128) {
    let calls = Cell::new(0);
    let start = Instant::now();
    let result = call_with_retry(
        &POLICY,
        || 1.0,
        || {
            let answer = answers[calls.get()];
            calls.set(calls.get() + 1);
            async move {
                if let Some(answer) = answer {
                    answer
                } else {
                    sleep(Duration::from_secs(3600)).await;
                    Ok(0)
                }
            }
        },
    )
    .await;
    (result, calls.get(), start.elapsed().as_millis())
}

#[tokio::test(start_paused = true)]
#[ignore = "exercise"]
async fn exercise_7_retry_only_what_can_change() {
    let down = Some(Err(CallError::Unavailable));
    let refused = Some(Err(CallError::Refused));
    assert_eq!(run(&[Some(Ok(1))]).await, (Ok(1), 1, 0));
    assert_eq!(run(&[down, down, Some(Ok(2))]).await, (Ok(2), 3, 300));
    assert_eq!(
        run(&[refused, Some(Ok(3))]).await,
        (Err(CallError::Refused), 1, 0)
    );
    assert_eq!(
        run(&[down, down, down, Some(Ok(4))]).await,
        (Err(CallError::Unavailable), 3, 300)
    );
    assert_eq!(
        run(&[None, None, None]).await,
        (Err(CallError::TimedOut), 3, 3300)
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_8_a_repeated_request_stores_once() {
    let five = NewReading {
        meter: "kitchen".to_owned(),
        kwh: 5,
    };
    let six = NewReading {
        kwh: 6,
        ..five.clone()
    };
    let book = Book::default();
    assert_eq!(book.record("a", five.clone()), Recorded::Created(1));
    assert_eq!(book.record("a", five.clone()), Recorded::Replayed(1));
    assert_eq!(book.record("a", six), Recorded::KeyReused);
    // Another key is another request, even with the same numbers.
    assert_eq!(book.record("b", five.clone()), Recorded::Created(2));
    assert_eq!(book.ledger.lock().unwrap().saved.len(), 2);

    for _ in 0..50 {
        let book = Book::default();
        let start = Barrier::new(8);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    start.wait();
                    book.record("same", five.clone());
                });
            }
        });
        assert_eq!(book.ledger.lock().unwrap().saved.len(), 1);
    }
}
