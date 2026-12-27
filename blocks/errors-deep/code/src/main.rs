//! Checks the files of several meters and says which one is wrong, where, and why.
//!
//! Run it with `cargo run -p errors-deep -- <file>...`.

use std::env;
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::process::ExitCode;

use anyhow::Context;

/// Why one line is not a reading.
#[derive(Debug, thiserror::Error)]
enum ReadingError {
    #[error("a day and a value are needed")]
    TwoWords,
    #[error("the value is not a number")]
    Value(#[from] ParseIntError),
}

/// Which line is not a reading.
#[derive(Debug, thiserror::Error)]
#[error("line {line} is wrong")]
struct LineError {
    line: usize,
    source: ReadingError,
}

/// The value of a line such as `2026-01-04 1200`.
fn read_value(line: &str) -> Result<u32, ReadingError> {
    let (_day, value) = line.split_once(' ').ok_or(ReadingError::TwoWords)?;
    let value = value.parse::<u32>()?;
    Ok(value)
}

/// All values of a text.
fn read_values(text: &str) -> Result<Vec<u32>, LineError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| {
            read_value(line).map_err(|source| LineError {
                line: index + 1,
                source,
            })
        })
        .collect()
}

fn check(path: &str) -> anyhow::Result<usize> {
    let text = fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    let values = read_values(&text).with_context(|| format!("{path} is damaged"))?;
    Ok(values.len())
}

/// 2: a file is damaged. 1: the system failed.
fn code_for(error: &anyhow::Error) -> u8 {
    if error.downcast_ref::<LineError>().is_some() {
        2
    } else {
        1
    }
}

fn main() -> ExitCode {
    let mut worst = 0;
    for path in env::args().skip(1) {
        match check(&path) {
            Ok(count) => println!("{path}: {count} readings"),
            Err(error) => {
                eprintln!("error: {error:#}");
                if let Some(cause) = error.downcast_ref::<io::Error>()
                    && cause.kind() == io::ErrorKind::NotFound
                {
                    eprintln!("  is the name right?");
                }
                worst = worst.max(code_for(&error));
            }
        }
    }
    ExitCode::from(worst)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::{check, code_for, read_values};

    #[test]
    fn a_damaged_line_keeps_the_whole_chain() {
        let error = read_values("a 1\nb x\n").expect_err("line 2 is damaged");
        assert_eq!(error.to_string(), "line 2 is wrong");
        let reading = error.source().expect("the reading");
        assert_eq!(reading.to_string(), "the value is not a number");
        let number = reading.source().expect("the number");
        assert_eq!(number.to_string(), "invalid digit found in string");
        assert!(number.source().is_none());
    }

    #[test]
    fn a_missing_word_has_no_cause() {
        let error = read_values("a\n").expect_err("one word");
        assert!(
            error
                .source()
                .is_some_and(|reading| reading.source().is_none())
        );
    }

    #[test]
    fn a_missing_file_is_the_fault_of_the_system() {
        let error = check("no-such-file.txt").expect_err("no file");
        assert_eq!(error.to_string(), "cannot read no-such-file.txt");
        assert_eq!(code_for(&error), 1);
    }

    #[test]
    fn context_does_not_hide_the_type() {
        let error = read_values("a\n").expect_err("one word");
        let error = anyhow::Error::new(error).context("flat.txt is damaged");
        assert_eq!(
            format!("{error:#}"),
            "flat.txt is damaged: line 1 is wrong: a day and a value are needed"
        );
        assert_eq!(code_for(&error), 2);
    }
}
