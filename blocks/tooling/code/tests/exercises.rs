//! Tests of the exercises. They are ignored until you solve them: `cargo test -p tooling -- --ignored`.

use std::cell::Cell;

use tooling::{Request, features_to_build, lock_changes, may_take, smallest_failing};

#[test]
#[ignore = "exercise"]
fn exercise_1_may_take() {
    let cases = [
        ((1, 2, 3), (1, 2, 3), true),
        ((1, 2, 3), (1, 9, 0), true),
        ((1, 2, 3), (1, 2, 2), false),
        ((1, 2, 3), (1, 1, 9), false),
        ((1, 2, 3), (2, 0, 0), false),
        ((0, 2, 3), (0, 2, 9), true),
        ((0, 2, 3), (0, 3, 0), false),
        ((0, 2, 3), (0, 2, 2), false),
        ((0, 2, 3), (1, 2, 3), false),
        ((0, 0, 3), (0, 0, 3), true),
        ((0, 0, 3), (0, 0, 4), false),
    ];
    for (wanted, offered, expected) in cases {
        assert_eq!(
            may_take(wanted, offered),
            expected,
            "wanted {wanted:?}, offered {offered:?}"
        );
    }
}

fn request(default_features: bool, features: &[&str]) -> Request {
    Request {
        default_features,
        features: features.iter().map(|name| (*name).to_string()).collect(),
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_features_to_build() {
    let build = |requests: &[Request]| -> Vec<String> {
        features_to_build(&["std", "color"], requests)
            .into_iter()
            .collect()
    };
    assert_eq!(build(&[request(true, &[])]), ["color", "std"]);
    assert_eq!(build(&[request(false, &["json"])]), ["json"]);
    // One crate wants less, another does not: the library is built once, with everything.
    let both = [request(false, &["json", "std"]), request(true, &["yaml"])];
    assert_eq!(build(&both), ["color", "json", "std", "yaml"]);
    let less = [request(false, &["json"]), request(false, &["yaml", "json"])];
    assert_eq!(build(&less), ["json", "yaml"]);
}

#[test]
#[ignore = "exercise"]
fn exercise_3_lock_changes() {
    let old = [("serde", "1.0.1"), ("rand", "0.9.0"), ("axum", "0.8.1")];
    let new = [("tokio", "1.5.0"), ("axum", "0.8.1"), ("serde", "1.0.9")];
    assert_eq!(
        lock_changes(&old, &new),
        ["- rand 0.9.0", "serde 1.0.1 -> 1.0.9", "+ tokio 1.5.0"]
    );
    assert_eq!(lock_changes(&old, &old), Vec::<String>::new());
    assert_eq!(
        lock_changes(&[], &[("b", "2.0.0"), ("a", "1.0.0")]),
        ["+ a 1.0.0", "+ b 2.0.0"]
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_4_smallest_failing() {
    for limit in [0, 1, 2, 101, 65_536, 3_999_999_999, u32::MAX] {
        for found in [limit, limit.saturating_add(1), u32::MAX] {
            let calls = Cell::new(0);
            let smallest = smallest_failing(found, |number| {
                calls.set(calls.get() + 1);
                number >= limit
            });
            assert_eq!(smallest, limit, "found {found}");
            assert!(calls.get() <= 40, "{} calls for {limit}", calls.get());
        }
    }
}
