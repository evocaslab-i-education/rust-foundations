//! Tests of the exercises. They are ignored until you solve them: `cargo test -p traits-deep -- --ignored`.

use std::collections::HashSet;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

use traits_deep::{Login, Tags, Task, Vector};

fn login(name: &str) -> Login {
    Login(name.to_owned())
}

fn task(priority: u8, title: &str) -> Task {
    Task {
        priority,
        title: title.to_owned(),
    }
}

fn tags(names: &[&str]) -> Tags {
    Tags(names.iter().map(ToString::to_string).collect())
}

#[test]
#[ignore = "exercise"]
fn exercise_1_vector_add() {
    let sum = Vector { x: 1, y: 2 } + Vector { x: 3, y: -5 };
    assert_eq!(sum, Vector { x: 4, y: -3 });
}

#[test]
#[ignore = "exercise"]
fn exercise_2_vector_times() {
    assert_eq!(3 * Vector { x: 2, y: -1 }, Vector { x: 6, y: -3 });
    assert_eq!(-1 * Vector { x: 2, y: -1 }, Vector { x: -2, y: 1 });
}

#[test]
#[ignore = "exercise"]
fn exercise_3_task_order() {
    let mut tasks = vec![task(1, "sleep"), task(5, "test"), task(5, "build")];
    tasks.sort();
    assert_eq!(tasks, [task(5, "build"), task(5, "test"), task(1, "sleep")]);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_tags() {
    assert_eq!(tags(&["home", "urgent"]).to_string(), "#home #urgent");
    assert_eq!(tags(&["home"]).to_string(), "#home");
    assert_eq!(tags(&[]).to_string(), "");
}

#[test]
#[ignore = "exercise"]
fn exercise_5_login_eq() {
    assert_eq!(login("Ada"), login("aDA"));
    assert_eq!(login("Їжак"), login("їЖАК"));
    assert_ne!(login("Ada"), login("Adam"));
}

#[test]
#[ignore = "exercise"]
fn exercise_6_login_hash() {
    let mut seen = HashSet::new();
    assert!(seen.insert(login("Ada")));
    assert!(!seen.insert(login("ADA")), "the same name went in twice");
    assert!(!seen.insert(login("ada")), "the same name went in twice");
    assert!(seen.insert(login("Bo")));
    assert_eq!(seen.len(), 2);

    // The hash also has to tell different names apart: a constant would make the set slow.
    let builder = BuildHasherDefault::<DefaultHasher>::default();
    let hashes: HashSet<u64> = ["ada", "bo", "cy", "di"]
        .iter()
        .map(|name| builder.hash_one(login(name)))
        .collect();
    assert!(hashes.len() > 1, "every name has the same hash");
}
