//! Tests of the exercises. They are ignored until you solve them: `cargo test -p intro -- --ignored`.

use intro::{buy_two, change, change_message, minutes_between};

#[test]
#[ignore = "exercise"]
fn exercise_1_change() {
    assert_eq!(change(85, 100), Some(15));
    assert_eq!(change(100, 100), Some(0));
    assert_eq!(change(101, 100), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_change_message() {
    assert_eq!(change_message("85", "100"), "change 15");
    assert_eq!(change_message("100", "100"), "change 0");
    assert_eq!(change_message("200", "100"), "not enough money");
    assert_eq!(change_message("ten", "100"), "not a number");
    assert_eq!(change_message("10", "-5"), "not a number");
}

#[test]
#[ignore = "exercise"]
fn exercise_3_minutes_between() {
    assert_eq!(minutes_between(9, 0, 9, 45), Some(45));
    assert_eq!(minutes_between(9, 50, 10, 5), Some(15));
    assert_eq!(minutes_between(0, 0, 23, 59), Some(1439));
    assert_eq!(minutes_between(12, 0, 12, 0), Some(0));
    assert_eq!(minutes_between(10, 5, 9, 50), None);
    assert_eq!(minutes_between(24, 0, 24, 30), None);
    assert_eq!(minutes_between(23, 0, 24, 0), None);
    assert_eq!(minutes_between(9, 60, 10, 30), None);
    assert_eq!(minutes_between(9, 0, 10, 60), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_buy_two() {
    assert_eq!(buy_two(100, 30, 45), Some(25));
    assert_eq!(buy_two(100, 60, 40), Some(0));
    assert_eq!(buy_two(100, 60, 41), None);
    assert_eq!(buy_two(100, 120, 0), None);
    assert_eq!(buy_two(100, u32::MAX, 1), None);
}
