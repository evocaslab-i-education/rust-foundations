//! Tests of the exercises. They are ignored until you solve them: `cargo test -p basics -- --ignored`.

use basics::{Finish, Outcome, average_time, describe, fastest, gaps, parse_finish};

fn timed(name: &str, seconds: u32) -> Finish {
    Finish {
        name: name.to_string(),
        outcome: Outcome::Time(seconds),
    }
}

fn dnf(name: &str) -> Finish {
    Finish {
        name: name.to_string(),
        outcome: Outcome::DidNotFinish,
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_1_parse_finish() {
    assert_eq!(parse_finish("ada 754"), Some(timed("ada", 754)));
    assert_eq!(parse_finish("  bo   dnf "), Some(dnf("bo")));
    assert_eq!(parse_finish("cy fast"), None);
    assert_eq!(parse_finish("cy"), None);
    assert_eq!(parse_finish("cy 10 20"), None);
    assert_eq!(parse_finish(""), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_describe() {
    assert_eq!(describe(&timed("ada", 754)), "ada: 754 s");
    assert_eq!(describe(&dnf("bo")), "bo: did not finish");
}

#[test]
#[ignore = "exercise"]
fn exercise_3_fastest() {
    let results = [
        timed("ada", 70),
        dnf("bo"),
        timed("cy", 64),
        timed("di", 64),
    ];
    assert_eq!(fastest(&results), Some("cy".to_string()));
    assert_eq!(fastest(&[dnf("bo")]), None);
    assert_eq!(fastest(&[]), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_average_time() {
    let results = [
        timed("ada", 70),
        dnf("bo"),
        timed("cy", 65),
        timed("di", 68),
    ];
    assert_eq!(average_time(&results), Some(67));
    assert_eq!(average_time(&[dnf("bo")]), None);
    assert_eq!(average_time(&[]), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_gaps() {
    assert_eq!(gaps(&[60, 62, 70]), [2, 8]);
    assert_eq!(gaps(&[60, 60]), [0]);
    assert_eq!(gaps(&[60]), Vec::<u32>::new());
    assert_eq!(gaps(&[]), Vec::<u32>::new());
}
