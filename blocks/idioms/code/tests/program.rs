//! Meterbook from the outside: these tests see only what is `pub`.

use std::fs;
use std::process::Command;

use idioms::meterbook::{Clock, exit_code, run};

/// A clock that always shows the same day.
struct FixedClock;

impl Clock for FixedClock {
    fn today(&self) -> String {
        "2026-05-01".to_string()
    }
}

/// Write a file for one test and return its path. Tests run at the same time: give each its own name.
fn new_file(name: &str, text: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, text).expect("the test can write its file");
    path
}

/// The arguments as `run` wants them.
fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn add_today_takes_the_day_from_the_clock() {
    let path = new_file("today.txt", "2026-04-26 100\n");
    let lines = run(&args(&[&path, "add", "today", "140"]), &FixedClock).unwrap_or_default();
    assert_eq!(
        lines,
        [
            "2026-04-26 .. 2026-05-01: used 40",
            "highest: 40 units, up to 2026-05-01"
        ]
    );
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n2026-05-01 140\n");
}

#[test]
fn a_refused_reading_leaves_the_file_alone() {
    let path = new_file("refused.txt", "2026-04-26 100\n");
    let error = run(&args(&[&path, "add", "today", "90"]), &FixedClock).err();
    assert_eq!(error.map(|error| exit_code(&error)), Some(2));
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n");
}

#[test]
fn a_day_in_another_form_never_reaches_the_file() {
    let path = new_file("form.txt", "2026-04-26 100\n");
    let error = run(&args(&[&path, "add", "01.05.2026", "140"]), &FixedClock).err();
    assert_eq!(error.map(|error| exit_code(&error)), Some(2));
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n");
}

#[test]
fn the_program_reports_a_missing_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_idioms"))
        .arg("no-such-file.txt")
        .output()
        .expect("the program starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty(), "errors do not go to stdout");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.starts_with("error: cannot read the file"), "{said}");
}
