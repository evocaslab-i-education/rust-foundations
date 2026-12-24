//! Tests of the exercises. They are ignored until you solve them: `cargo test -p testing -- --ignored`.

use testing::{Clock, Notifier, decode, encode, greeting, page_range, slug, warn_low_stock};

struct FixedClock(u8);

impl Clock for FixedClock {
    fn hour(&self) -> u8 {
        self.0
    }
}

#[derive(Default)]
struct Recorded(Vec<String>);

impl Notifier for Recorded {
    fn notify(&mut self, message: &str) {
        self.0.push(message.to_owned());
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_1_slug() {
    let cases = [
        ("Hello, World!", "hello-world"),
        ("  Rust   2024  ", "rust-2024"),
        ("Привіт, Світе", "привіт-світе"),
        ("--a--b--", "a-b"),
        ("!!!", ""),
        ("", ""),
    ];
    for (title, expected) in cases {
        assert_eq!(slug(title), expected, "title {title:?}");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_greeting() {
    let cases = [
        (0, "Good evening"),
        (4, "Good evening"),
        (5, "Good morning"),
        (11, "Good morning"),
        (12, "Good afternoon"),
        (17, "Good afternoon"),
        (18, "Good evening"),
        (23, "Good evening"),
    ];
    for (hour, expected) in cases {
        assert_eq!(greeting(&FixedClock(hour)), expected, "hour {hour}");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_3_warn_low_stock() {
    let mut recorded = Recorded::default();
    let stock = [("tea", 2), ("coffee", 10), ("milk", 0)];
    assert_eq!(warn_low_stock(&stock, 3, &mut recorded), 2);
    assert_eq!(recorded.0, ["low stock: tea", "low stock: milk"]);
    assert_eq!(warn_low_stock(&stock, 0, &mut recorded), 0);
    assert_eq!(recorded.0.len(), 2);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_encode() {
    assert_eq!(encode("aaab"), [('a', 3), ('b', 1)]);
    assert_eq!(encode("abab"), [('a', 1), ('b', 1), ('a', 1), ('b', 1)]);
    assert_eq!(encode("її"), [('ї', 2)]);
    assert_eq!(encode(""), Vec::new());
}

#[test]
#[ignore = "exercise"]
fn exercise_5_decode() {
    assert_eq!(decode(&[('a', 2), ('b', 1)]), "aab");
    assert_eq!(decode(&[]), "");
    // A property: decoding what was encoded gives the text back. The inputs come from a tiny
    // generator with a fixed seed, so a failure repeats.
    let mut seed: u32 = 1;
    for _ in 0..500 {
        let mut text = String::new();
        for _ in 0..seed % 20 {
            seed = seed.wrapping_mul(75).wrapping_add(74) % 65_537;
            text.push(['a', 'b', ' ', 'ї'][(seed % 4) as usize]);
        }
        seed = seed.wrapping_mul(75).wrapping_add(74) % 65_537;
        assert_eq!(decode(&encode(&text)), text, "text {text:?}");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_6_page_range() {
    assert_eq!(page_range(25, 1, 10), 0..10);
    assert_eq!(page_range(25, 3, 10), 20..25);
    assert_eq!(page_range(25, 4, 10), 25..25);
    assert_eq!(page_range(20, 2, 10), 10..20);
    assert_eq!(page_range(25, 0, 10), 0..0);
    assert_eq!(page_range(25, 1, 0), 0..0);
    assert_eq!(page_range(25, usize::MAX, usize::MAX), 25..25);
}
