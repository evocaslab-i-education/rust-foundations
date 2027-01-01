//! The program as a person runs it.

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// `add-person ada` with `password` typed at the prompt.
fn add_person(database: &str, password: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_auth"))
        .args([database, "add-person", "ada"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let mut input = child.stdin.take().expect("its input");
    writeln!(input, "{password}").expect("it reads the password");
    drop(input);
    child.wait_with_output().expect("it ends")
}

#[test]
fn a_short_password_is_refused() {
    let file = std::env::temp_dir().join(format!("auth-{}-short.db", std::process::id()));
    let _ = std::fs::remove_file(&file);
    // The second is 14 characters in 28 bytes: characters are counted, not bytes.
    for password in ["too-short", "паролькороткий"] {
        let output = add_person(&file.to_string_lossy(), password);
        let told = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{told}");
        assert!(
            told.contains("a password needs at least 15 characters"),
            "{told}"
        );
        assert!(!file.exists(), "no database is made");
    }
}
