//! Tests of the exercises. They are ignored until you solve them: `cargo test -p ownership -- --ignored`.

use std::borrow::Cow;

use ownership::{
    Chain, Log, OutOfRange, Percent, append_total, longer, squeeze_spaces, trim_zeros,
};

#[test]
#[ignore = "exercise"]
fn exercise_1_append_total() {
    assert_eq!(append_total(vec![1, 2, 3]), [1, 2, 3, 6]);
    assert_eq!(append_total(Vec::new()), [0]);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_longer() {
    assert_eq!(longer("a", "abc"), "abc");
    assert_eq!(longer("мир", "hello"), "hello");
    // "мир" has 3 characters and 6 bytes.
    assert_eq!(longer("мир", "four"), "four");
    assert_eq!(longer("ab", "cd"), "ab");
}

#[test]
#[ignore = "exercise"]
fn exercise_3_trim_zeros() {
    assert_eq!(trim_zeros(&[0, 0, 1, 0, 2, 0]), [1, 0, 2]);
    assert_eq!(trim_zeros(&[5]), [5]);
    assert_eq!(trim_zeros(&[0, 0]), []);
    assert_eq!(trim_zeros(&[]), []);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_squeeze_spaces() {
    assert_eq!(squeeze_spaces("a   b  c"), "a b c");
    assert_eq!(squeeze_spaces("   "), " ");
    assert!(matches!(squeeze_spaces("a b c"), Cow::Borrowed("a b c")));
    assert!(matches!(squeeze_spaces("a  b"), Cow::Owned(_)));
}

#[test]
#[ignore = "exercise"]
fn exercise_5_percent() {
    assert_eq!(Percent::try_from(0).map(Percent::value), Ok(0));
    assert_eq!(Percent::try_from(100).map(Percent::value), Ok(100));
    assert_eq!(Percent::try_from(101), Err(OutOfRange(101)));
    assert_eq!(Percent::try_from(-1), Err(OutOfRange(-1)));
    // 256 would become 0 with `as u8`.
    assert_eq!(Percent::try_from(256), Err(OutOfRange(256)));
}

#[test]
#[ignore = "exercise"]
fn exercise_6_log() {
    let log = Log::default();
    let shared = &log;
    log.record("start");
    shared.record("stop");
    assert_eq!(log.lines(), ["start", "stop"]);
}

#[test]
#[ignore = "exercise"]
fn exercise_7_chain_sum() {
    let chain = Chain::Link(2, Box::new(Chain::Link(40, Box::new(Chain::End))));
    assert_eq!(chain.sum(), 42);
    assert_eq!(Chain::End.sum(), 0);
}
