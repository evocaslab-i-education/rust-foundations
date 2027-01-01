//! Tests of the exercises. They are ignored until you solve them: `cargo test -p capstone -- --ignored`.

use capstone::{Task, Tracker, TrackerError};

fn task(id: u32, title: &str, done: bool) -> Task {
    Task {
        id,
        title: title.into(),
        done,
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_1_add() {
    let mut tracker = Tracker::default();
    assert_eq!(tracker.add("  write  "), Ok(1));
    assert_eq!(tracker.add("test"), Ok(2));
    assert_eq!(tracker.add("   "), Err(TrackerError::EmptyTitle));
    assert_eq!(
        tracker.tasks,
        [task(1, "write", false), task(2, "test", false)]
    );
    tracker.tasks.remove(0);
    assert_eq!(tracker.add("again"), Ok(3));
}

#[test]
#[ignore = "exercise"]
fn exercise_2_complete() {
    let mut tracker = Tracker {
        tasks: vec![task(4, "a", false)],
    };
    assert_eq!(tracker.complete(4), Ok(()));
    assert_eq!(tracker.complete(4), Ok(()));
    assert!(tracker.tasks[0].done);
    assert_eq!(tracker.complete(1), Err(TrackerError::NoSuchTask(1)));

    // Only the task with this id changes, wherever it stands.
    let mut two = Tracker {
        tasks: vec![task(1, "a", false), task(4, "b", false)],
    };
    assert_eq!(two.complete(4), Ok(()));
    assert_eq!(two.complete(9), Err(TrackerError::NoSuchTask(9)));
    assert!(!two.tasks[0].done && two.tasks[1].done);
}

#[test]
#[ignore = "exercise"]
fn exercise_3_open() {
    let tracker = Tracker {
        tasks: vec![task(1, "a", false), task(2, "b", true), task(3, "c", false)],
    };
    let ids: Vec<u32> = tracker.open().iter().map(|t| t.id).collect();
    assert_eq!(ids, [1, 3]);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_to_json() {
    let tracker = Tracker {
        tasks: vec![task(1, "a \"quoted\" title", true)],
    };
    let value: serde_json::Value = serde_json::from_str(&tracker.to_json().unwrap()).unwrap();
    assert_eq!(
        value,
        serde_json::json!({"tasks": [{"id": 1, "title": "a \"quoted\" title", "done": true}]})
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_5_from_json() {
    let text = r#"{"tasks":[{"id":2,"title":"b","done":false}]}"#;
    assert_eq!(
        Tracker::from_json(text).unwrap().tasks,
        [task(2, "b", false)]
    );
    assert!(Tracker::from_json("{").is_err());
}

#[test]
#[ignore = "exercise"]
fn exercise_6_remove() {
    let mut tracker = Tracker {
        tasks: vec![
            task(1, "a", false),
            task(2, "b", true),
            task(3, "c", false),
            task(4, "d", false),
        ],
    };
    assert_eq!(tracker.remove(2), Ok(task(2, "b", true)));
    assert_eq!(
        tracker.tasks,
        [
            task(1, "a", false),
            task(3, "c", false),
            task(4, "d", false)
        ]
    );
    assert_eq!(tracker.remove(2), Err(TrackerError::NoSuchTask(2)));
    assert_eq!(tracker.remove(99), Err(TrackerError::NoSuchTask(99)));
}
