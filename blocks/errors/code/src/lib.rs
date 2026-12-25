//! Exercises of the errors block: times of day. Replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p errors -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

/// Why a text is not a time of day.
#[derive(Debug, PartialEq, Eq)]
pub enum TimeError {
    /// There is no `:`.
    NoColon,
    /// A part is not a whole number; carries that part.
    NotANumber(String),
    /// Hours above 23 or minutes above 59.
    OutOfRange,
}

/// Why a line of a list of times is wrong.
#[derive(Debug, PartialEq, Eq)]
pub struct LineError {
    /// The line number, counting from 1.
    pub line: usize,
    /// What is wrong with it.
    pub cause: TimeError,
}

/// Why the length of a shift cannot be computed.
#[derive(Debug, PartialEq, Eq)]
pub enum ShiftError {
    /// The start is not a time.
    Start(TimeError),
    /// The end is not a time.
    End(TimeError),
    /// The end is earlier than the start.
    EndsBeforeStart,
}

/// Exercise 1. Read a time such as `09:30` and return the minutes since midnight. There are no
/// spaces to remove. The text is split at its first `:`.
///
/// # Errors
///
/// [`TimeError::NoColon`] without a `:`, [`TimeError::NotANumber`] for the first part (hours,
/// then minutes) that is not a whole number, [`TimeError::OutOfRange`] for hours above 23 or
/// minutes above 59.
pub fn parse_time(text: &str) -> Result<u32, TimeError> {
    todo!()
}

/// Exercise 2. One time per line: return the minutes of each, in order.
///
/// # Errors
///
/// [`LineError`] for the first line that is not a time.
pub fn parse_times(text: &str) -> Result<Vec<u32>, LineError> {
    todo!()
}

/// Exercise 3. The minutes from `start` to `end` of one day.
///
/// # Errors
///
/// [`ShiftError`]: the start is checked first, then the end, then their order.
pub fn shift_length(start: &str, end: &str) -> Result<u32, ShiftError> {
    todo!()
}

/// Exercise 4. The line to show a person: `start: <reason>`, `end: <reason>` or
/// `the shift ends before it starts`. The reasons are `no colon`, `` `x` is not a number ``
/// (with the part in place of `x`) and `no such time`.
#[must_use]
pub fn explain(error: &ShiftError) -> String {
    todo!()
}

/// Exercise 5. The total minutes of all `(start, end)` shifts.
///
/// # Errors
///
/// The number of the first wrong shift, counting from 1, and its [`ShiftError`].
pub fn total_minutes(shifts: &[(&str, &str)]) -> Result<u32, (usize, ShiftError)> {
    todo!()
}
