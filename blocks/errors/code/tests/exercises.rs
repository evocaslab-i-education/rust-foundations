//! Tests of the exercises. They are ignored until you solve them: `cargo test -p errors -- --ignored`.

use errors::{
    LineError, ShiftError, TimeError, explain, parse_time, parse_times, shift_length, total_minutes,
};

fn not_a_number(part: &str) -> TimeError {
    TimeError::NotANumber(String::from(part))
}

#[test]
#[ignore = "exercise"]
fn exercise_1_parse_time() {
    assert_eq!(parse_time("00:00"), Ok(0));
    assert_eq!(parse_time("09:30"), Ok(570));
    assert_eq!(parse_time("23:59"), Ok(1439));
    assert_eq!(parse_time("0930"), Err(TimeError::NoColon));
    assert_eq!(parse_time("ab:cd"), Err(not_a_number("ab")));
    assert_eq!(parse_time("09:"), Err(not_a_number("")));
    assert_eq!(parse_time("12:30:15"), Err(not_a_number("30:15")));
    assert_eq!(parse_time("24:00"), Err(TimeError::OutOfRange));
    assert_eq!(parse_time("10:60"), Err(TimeError::OutOfRange));
}

#[test]
#[ignore = "exercise"]
fn exercise_2_parse_times() {
    assert_eq!(parse_times("00:01\n01:00"), Ok(vec![1, 60]));
    assert_eq!(parse_times(""), Ok(Vec::new()));
    assert_eq!(
        parse_times("00:01\nnoon\n25:00"),
        Err(LineError {
            line: 2,
            cause: TimeError::NoColon
        })
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_3_shift_length() {
    assert_eq!(shift_length("09:00", "17:30"), Ok(510));
    assert_eq!(shift_length("09:00", "09:00"), Ok(0));
    assert_eq!(
        shift_length("x", "y"),
        Err(ShiftError::Start(TimeError::NoColon))
    );
    assert_eq!(
        shift_length("09:00", "25:00"),
        Err(ShiftError::End(TimeError::OutOfRange))
    );
    assert_eq!(
        shift_length("17:00", "09:00"),
        Err(ShiftError::EndsBeforeStart)
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_4_explain() {
    assert_eq!(
        explain(&ShiftError::Start(TimeError::NoColon)),
        "start: no colon"
    );
    assert_eq!(
        explain(&ShiftError::Start(not_a_number("x"))),
        "start: `x` is not a number"
    );
    assert_eq!(
        explain(&ShiftError::End(not_a_number("half"))),
        "end: `half` is not a number"
    );
    assert_eq!(
        explain(&ShiftError::End(TimeError::OutOfRange)),
        "end: no such time"
    );
    assert_eq!(
        explain(&ShiftError::EndsBeforeStart),
        "the shift ends before it starts"
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_5_total_minutes() {
    assert_eq!(
        total_minutes(&[("09:00", "12:30"), ("13:00", "17:00")]),
        Ok(450)
    );
    assert_eq!(total_minutes(&[]), Ok(0));
    assert_eq!(
        total_minutes(&[("09:00", "10:00"), ("14:00", "13:00"), ("bad", "15:00")]),
        Err((2, ShiftError::EndsBeforeStart))
    );
    assert_eq!(
        total_minutes(&[("bad", "10:00")]),
        Err((1, ShiftError::Start(TimeError::NoColon)))
    );
}
