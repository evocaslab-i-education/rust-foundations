//! Tests of the exercises. They are ignored until you solve them: `cargo test -p idioms -- --ignored`.

use idioms::{Booking, Cents, Command, CommandError, Email, Hours, Seat, read_command, refund};

#[test]
#[ignore = "exercise"]
fn exercise_1_email() {
    assert_eq!(
        Email::parse("ann@example.org").map(|email| email.as_str().to_owned()),
        Some(String::from("ann@example.org"))
    );
    for bad in ["", "ann", "@example.org", "ann@", "a@b@c", "a b@c", "a@c "] {
        assert_eq!(Email::parse(bad), None, "{bad:?} must be rejected");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_seat() {
    for row in 'A'..='H' {
        for place in 1..=20 {
            let text = format!("{row}{place}");
            let shown = Seat::parse(&text).map(|seat| seat.to_string());
            assert_eq!(shown, Some(text));
        }
    }
    for bad in [
        "", "C", "12", "I1", "c12", "C0", "C21", "C012", "C+1", "C-1", " C1", "C1 ", "CC1", "Ї1",
        "C1A", "C300",
    ] {
        assert_eq!(Seat::parse(bad), None, "{bad:?} must be rejected");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_3_refund() {
    let cases = [(48, 1501), (24, 1501), (23, 750), (2, 750), (1, 0), (0, 0)];
    for (left, back) in cases {
        assert_eq!(refund(Cents(1501), Hours(left)), Cents(back), "{left} h");
    }
    assert_eq!(refund(Cents(10), Hours(1000)), Cents(10));
}

#[test]
#[ignore = "exercise"]
fn exercise_4_pay() {
    let receipt = |text: &str| Booking::Paid {
        receipt: text.to_string(),
    };
    let held = || Booking::Held { until: 30 };
    assert_eq!(held().pay(29, "r1".to_string()), receipt("r1"));
    assert_eq!(held().pay(30, "r1".to_string()), receipt("r1"));
    assert_eq!(held().pay(31, "r1".to_string()), Booking::Cancelled);
    assert_eq!(receipt("r1").pay(5, "r2".to_string()), receipt("r1"));
    let cancelled = Booking::Cancelled.pay(5, "r2".to_string());
    assert_eq!(cancelled, Booking::Cancelled);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_read_command() {
    let seat = |text: &str| Seat::parse(text).expect("the test names a real seat");
    let cases = [
        ("list", Ok(Command::List)),
        ("  list ", Ok(Command::List)),
        ("cancel C12", Ok(Command::Cancel(seat("C12")))),
        ("book A1", Ok(Command::Book(vec![seat("A1")]))),
        (
            "book C13 C12",
            Ok(Command::Book(vec![seat("C13"), seat("C12")])),
        ),
        ("", Err(CommandError::Unknown)),
        ("Book A1", Err(CommandError::Unknown)),
        ("list C", Err(CommandError::WrongCount)),
        ("cancel", Err(CommandError::WrongCount)),
        ("cancel X1 X2", Err(CommandError::WrongCount)),
        ("book", Err(CommandError::WrongCount)),
        ("cancel X1", Err(CommandError::NotASeat("X1".to_string()))),
        (
            "book A1 X1 X2",
            Err(CommandError::NotASeat("X1".to_string())),
        ),
    ];
    for (line, expected) in cases {
        assert_eq!(read_command(line), expected, "line {line:?}");
    }
}
