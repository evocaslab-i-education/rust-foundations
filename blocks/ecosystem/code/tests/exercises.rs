//! Tests of the exercises. They are ignored until you solve them: `cargo test -p ecosystem -- --ignored`.

use std::collections::BTreeSet;

use ecosystem::{
    Config, ConfigError, DurationError, add_days, load_config, open_titles, parse_duration,
    payment_days, pick_winners, word_counts,
};
use rand::SeedableRng;
use rand::rngs::StdRng;

#[test]
#[ignore = "exercise"]
fn exercise_1_word_counts() {
    let counts = word_counts("Rust, rust and RUST. Привіт, привіт!");
    assert_eq!(counts.get("rust"), Some(&3));
    assert_eq!(counts.get("and"), Some(&1));
    assert_eq!(counts.get("привіт"), Some(&2));
    assert_eq!(counts.len(), 3);
    assert!(word_counts(" .,! ").is_empty());
}

#[test]
#[ignore = "exercise"]
fn exercise_2_parse_duration() {
    assert_eq!(parse_duration("1h30m15s"), Ok(5415));
    assert_eq!(parse_duration("90s"), Ok(90));
    assert_eq!(parse_duration("1s2h"), Ok(7201));
    assert_eq!(parse_duration(""), Err(DurationError::Empty));
    assert_eq!(parse_duration("10"), Err(DurationError::BadFormat));
    assert_eq!(parse_duration("h"), Err(DurationError::BadFormat));
    assert_eq!(parse_duration("5d"), Err(DurationError::BadFormat));
    assert_eq!(parse_duration("-1s"), Err(DurationError::BadFormat));
    assert_eq!(
        parse_duration("999999999999999999h"),
        Err(DurationError::TooLarge)
    );
    assert_eq!(
        parse_duration("18446744073709551615s1s"),
        Err(DurationError::TooLarge)
    );
    assert_eq!(parse_duration("1m2m"), Ok(180));
}

#[test]
#[ignore = "exercise"]
fn exercise_3_open_titles() {
    let json = r#"[{"title":"a"},{"title":"b","done":true},{"title":"c","done":false}]"#;
    assert_eq!(open_titles(json).unwrap(), ["a", "c"]);
    assert_eq!(open_titles("[]").unwrap(), Vec::<String>::new());
    assert!(open_titles(r#"{"title":"a"}"#).is_err());
}

#[test]
#[ignore = "exercise"]
fn exercise_4_add_days() {
    assert_eq!(add_days("2024-02-28", 1).unwrap(), "2024-02-29");
    assert_eq!(add_days("2025-01-01", -1).unwrap(), "2024-12-31");
    assert_eq!(add_days("2025-03-01", 0).unwrap(), "2025-03-01");
    assert!(add_days("2025-02-30", 1).is_err());
    assert!(add_days("2025-01-01", i64::MAX).is_err());
}

#[test]
#[ignore = "exercise"]
fn exercise_5_load_config() {
    let defaults = Config {
        host: String::from("127.0.0.1"),
        port: 8080,
    };
    assert_eq!(load_config("", None).unwrap(), defaults);
    let config = load_config("host = \"0.0.0.0\"\nport = 80", Some("9000")).unwrap();
    assert_eq!(config.host, "0.0.0.0");
    assert_eq!(config.port, 9000);
    assert_eq!(load_config("port = 80", None).unwrap().port, 80);
    assert!(matches!(
        load_config("colour = 1", None),
        Err(ConfigError::File(_))
    ));
    assert!(matches!(
        load_config("port = 70000", None),
        Err(ConfigError::File(_))
    ));
    assert!(matches!(
        load_config("", Some("70000")),
        Err(ConfigError::Port(text)) if text == "70000"
    ));
}

#[test]
#[ignore = "exercise"]
fn exercise_6_payment_days() {
    assert_eq!(
        payment_days("2026-01-31", 5).unwrap(),
        [
            "2026-01-31",
            "2026-02-28",
            "2026-03-31",
            "2026-04-30",
            "2026-05-31"
        ]
    );
    assert_eq!(
        payment_days("2027-12-29", 3).unwrap(),
        ["2027-12-29", "2028-01-29", "2028-02-29"]
    );
    assert_eq!(payment_days("2026-01-31", 0).unwrap(), Vec::<String>::new());
    assert!(payment_days("2026-02-30", 1).is_err());
    assert!(payment_days("9999-12-01", 2).is_err());
}

#[test]
#[ignore = "exercise"]
fn exercise_7_pick_winners() {
    let names: Vec<String> = ["Ada", "Alan", "Grace", "Edsger", "Barbara"]
        .map(String::from)
        .to_vec();
    let pick = |seed, count| pick_winners(&names, count, &mut StdRng::seed_from_u64(seed));

    let winners = pick(1, 3);
    assert_eq!(winners.len(), 3);
    assert_eq!(winners.iter().collect::<BTreeSet<_>>().len(), 3);
    assert!(winners.iter().all(|name| names.contains(name)));
    assert_eq!(pick(1, 3), winners, "the same seed gives the same winners");
    assert_eq!(pick(2, 99).len(), names.len());
    assert_eq!(pick(2, 0), Vec::<String>::new());
    let different: BTreeSet<Vec<String>> = (0..20).map(|seed| pick(seed, 2)).collect();
    assert!(
        different.len() > 1,
        "the result must depend on the generator"
    );
}
