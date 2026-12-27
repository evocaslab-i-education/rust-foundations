//! Step 1: an error that keeps its cause, written by hand.
//!
//! Run it with `cargo run -p errors-deep --example step1`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Why one line is not a reading.
#[derive(Debug)]
enum ReadingError {
    TwoWords,
    Value(ParseIntError),
}

impl fmt::Display for ReadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadingError::TwoWords => f.write_str("a day and a value are needed"),
            ReadingError::Value(_) => f.write_str("the value is not a number"),
        }
    }
}

impl Error for ReadingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ReadingError::TwoWords => None,
            ReadingError::Value(cause) => Some(cause),
        }
    }
}

impl From<ParseIntError> for ReadingError {
    fn from(cause: ParseIntError) -> ReadingError {
        ReadingError::Value(cause)
    }
}

/// The value of a line such as `2026-01-04 1200`.
fn read_value(line: &str) -> Result<u32, ReadingError> {
    let (_day, value) = line.split_once(' ').ok_or(ReadingError::TwoWords)?;
    let value = value.parse::<u32>()?;
    Ok(value)
}

fn main() {
    for line in ["2026-01-04 1200", "2026-01-18", "2026-02-01 13e0"] {
        match read_value(line) {
            Ok(value) => println!("{value}"),
            Err(error) => {
                println!("{error}");
                if let Some(cause) = error.source() {
                    println!("  because: {cause}");
                }
            }
        }
    }
}
