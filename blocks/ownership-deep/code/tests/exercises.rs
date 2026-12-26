//! Tests of the exercises. They are ignored until you solve them: `cargo test -p ownership-deep -- --ignored`.

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use ownership_deep::{Chain, Log, OutOfRange, Percent, Words, house, longer, squeeze_spaces};

#[test]
#[ignore = "exercise"]
fn exercise_1_longer() {
    assert_eq!(longer("a", "abc"), "abc");
    assert_eq!(longer("мир", "hello"), "hello");
    // "мир" has 3 characters and 6 bytes.
    assert_eq!(longer("мир", "four"), "four");
    assert_eq!(longer("ab", "cd"), "ab");
}

#[test]
#[ignore = "exercise"]
fn exercise_2_squeeze_spaces() {
    assert_eq!(squeeze_spaces("a   b  c"), "a b c");
    assert_eq!(squeeze_spaces("   "), " ");
    assert!(matches!(squeeze_spaces("a b c"), Cow::Borrowed("a b c")));
    assert!(matches!(squeeze_spaces("a  b"), Cow::Owned(_)));
    // Only spaces count, and the ends are not trimmed.
    assert_eq!(squeeze_spaces("  a\t\tb  "), " a\t\tb ");
    assert!(matches!(squeeze_spaces("a\t\tb"), Cow::Borrowed("a\t\tb")));
}

#[test]
#[ignore = "exercise"]
fn exercise_3_percent() {
    assert_eq!(Percent::try_from(0).map(Percent::value), Ok(0));
    assert_eq!(Percent::try_from(100).map(Percent::value), Ok(100));
    assert_eq!(Percent::try_from(101), Err(OutOfRange(101)));
    assert_eq!(Percent::try_from(-1), Err(OutOfRange(-1)));
    // 256 would become 0 with `as u8`.
    assert_eq!(Percent::try_from(256), Err(OutOfRange(256)));
}

#[test]
#[ignore = "exercise"]
fn exercise_4_log() {
    let log = Log::default();
    let shared = &log;
    log.record("start");
    shared.record("stop");
    log.record("stop");
    assert_eq!(log.lines(), ["start", "stop"]);
    log.record("start");
    assert_eq!(log.lines(), ["start", "stop", "start"]);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_chain_sum() {
    let chain = Chain::Link(2, Box::new(Chain::Link(40, Box::new(Chain::End))));
    assert_eq!(chain.sum(), 42);
    assert_eq!(Chain::End.sum(), 0);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_next_word() {
    let text = String::from("  12  new readings ");
    let first = {
        let mut words = Words::new(&text);
        let first = words.next_word();
        assert_eq!(words.next_word(), Some("new"));
        assert_eq!(words.next_word(), Some("readings"));
        assert_eq!(words.next_word(), None);
        assert_eq!(words.next_word(), None);
        first
    };
    // `words` is gone, and the word is still here.
    assert_eq!(first, Some("12"));
    assert_eq!(Words::new("").next_word(), None);
    assert_eq!(Words::new("one").next_word(), Some("one"));
}

#[test]
#[ignore = "exercise"]
fn exercise_7_house() {
    let cents = Rc::new(Cell::new(26));
    let tenants = house(&[10, 20], &cents);
    let costs = |tenants: &[ownership_deep::Tenant]| -> Vec<u32> {
        tenants.iter().map(|t| t.units * t.cents.get()).collect()
    };
    assert_eq!(costs(&tenants), [260, 520]);
    cents.set(30);
    assert_eq!(costs(&tenants), [300, 600]);
    assert_eq!(Rc::strong_count(&cents), 3);
    drop(tenants);
    assert_eq!(Rc::strong_count(&cents), 1);
}
