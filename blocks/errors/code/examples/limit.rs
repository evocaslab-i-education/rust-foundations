//! Reading with a limit: a file, or the standard input for `-`.
//!
//! Run it with `cargo run -p errors --example limit -- <file>`.

use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

/// The largest input the program takes: 1 MiB.
const LIMIT: u64 = 1024 * 1024;

/// Why the text could not be read.
#[derive(Debug)]
enum InputError {
    Read(io::Error),
    TooLarge(u64),
    NotText,
}

fn describe(error: &InputError) -> String {
    match error {
        InputError::Read(cause) => format!("cannot read: {cause}"),
        InputError::TooLarge(limit) => format!("the input is larger than {limit} bytes"),
        InputError::NotText => "the input is not UTF-8 text".to_string(),
    }
}

/// Read at most `limit` bytes. One byte more is asked for, to tell "just fits" from "too large".
fn read_limited(source: impl Read, limit: u64) -> Result<String, InputError> {
    let mut bytes = Vec::new();
    source
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(InputError::Read)?;
    if u64::try_from(bytes.len()).is_ok_and(|length| length > limit) {
        return Err(InputError::TooLarge(limit));
    }
    String::from_utf8(bytes).map_err(|_| InputError::NotText)
}

fn load(path: &str) -> Result<String, InputError> {
    if path == "-" {
        read_limited(io::stdin().lock(), LIMIT)
    } else {
        read_limited(File::open(path).map_err(InputError::Read)?, LIMIT)
    }
}

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: <file>, or - for the standard input");
        return ExitCode::from(2);
    };
    match load(&path) {
        Ok(text) => {
            println!("{} lines", text.lines().count());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::{InputError, read_limited};

    #[test]
    fn what_fits_is_read_and_one_byte_more_is_refused() {
        assert!(matches!(read_limited(&b"1234"[..], 4), Ok(text) if text == "1234"));
        assert!(matches!(
            read_limited(&b"12345"[..], 4),
            Err(InputError::TooLarge(4))
        ));
    }

    #[test]
    fn an_endless_input_stops_at_the_limit() {
        let endless = io::repeat(b'1');
        assert!(matches!(
            read_limited(endless, 1000),
            Err(InputError::TooLarge(1000))
        ));
    }

    #[test]
    fn a_letter_cut_by_the_limit_is_still_too_large() {
        // Each of these letters takes two bytes.
        assert!(matches!(
            read_limited("жж".as_bytes(), 2),
            Err(InputError::TooLarge(2))
        ));
        assert!(matches!(
            read_limited(&[0xff][..], 4),
            Err(InputError::NotText)
        ));
    }
}
