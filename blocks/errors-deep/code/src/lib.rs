//! Exercises of the errors-deep block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p errors-deep -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use std::path::Path;

/// Why a text is not a port number.
#[derive(Debug, PartialEq, Eq)]
pub enum PortError {
    /// Nothing but spaces.
    Empty,
    /// Not a number from 0 to 65535.
    NotANumber(ParseIntError),
    /// Port 0 cannot be used.
    Zero,
}

impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortError::Empty => f.write_str("the port is empty"),
            PortError::NotANumber(_) => f.write_str("the port is not a number from 0 to 65535"),
            PortError::Zero => f.write_str("port 0 cannot be used"),
        }
    }
}

impl Error for PortError {
    /// Exercise 2. The error that caused this one: the `ParseIntError` of `NotANumber`,
    /// nothing for the other variants.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        todo!()
    }
}

/// Exercise 1. Read a port number. Spaces around the number are allowed.
///
/// # Errors
///
/// [`PortError::Empty`], [`PortError::NotANumber`] or [`PortError::Zero`].
pub fn parse_port(text: &str) -> Result<u16, PortError> {
    todo!()
}

/// A line that could not be read as a number.
#[derive(Debug, thiserror::Error)]
#[error("line {line} is not a number")]
pub struct LineError {
    /// The line number, counting from 1.
    pub line: usize,
    /// What was wrong with it.
    pub source: ParseIntError,
}

/// Exercise 3. The sum of one whole number per line. Blank lines are skipped (but still counted
/// in the line number) and spaces around a number are allowed.
///
/// # Errors
///
/// [`LineError`] for the first line that is not a number.
pub fn sum_lines(text: &str) -> Result<i64, LineError> {
    todo!()
}

/// Exercise 4. The message of `error` and of each of its causes, joined with `": "`.
#[must_use]
pub fn error_chain(error: &dyn Error) -> String {
    todo!()
}

/// The settings of a program.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    /// The program name.
    pub name: String,
    /// The port to listen on.
    pub port: u16,
}

/// Why a settings text is wrong.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// A line without `=`.
    #[error("line {0} has no `=`")]
    BadLine(usize),
    /// A required key is absent.
    #[error("the key `{0}` is missing")]
    Missing(&'static str),
    /// The port is wrong.
    #[error("bad port")]
    Port(#[from] PortError),
}

/// Exercise 5. Read lines of the form `key=value` (spaces around keys and values are ignored,
/// blank lines and unknown keys are skipped). The key `port` is required, `name` is `app` when
/// absent. A port is read with [`parse_port`].
///
/// # Errors
///
/// [`ConfigError`] for the first bad line, a missing port or a bad port value.
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    todo!()
}

/// Exercise 6. Read the file at `path` and parse it with [`parse_config`]. Add context to the
/// errors: `cannot read <path>` and `invalid settings in <path>` (show the path with
/// `path.display()`).
///
/// # Errors
///
/// When the file cannot be read or the settings are wrong.
pub fn load_config(path: &Path) -> anyhow::Result<Config> {
    todo!()
}

/// Exercise 7. The exit code for an error of [`load_config`]: 2 for wrong settings, 66 when the
/// file does not exist, 1 for anything else. Look inside the error with `downcast_ref`.
#[must_use]
pub fn exit_code(error: &anyhow::Error) -> u8 {
    todo!()
}
