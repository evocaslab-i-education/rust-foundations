//! Exercises of the ownership block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p ownership -- --ignored`.
#![allow(
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "a `todo!()` body does not read or consume its arguments"
)]

use std::borrow::Cow;
use std::cell::RefCell;

/// Exercise 1. Take the list over, add the sum of its values at the end and give it back.
/// Do not clone the list. An empty list gets a 0.
#[must_use]
pub fn append_total(values: Vec<i64>) -> Vec<i64> {
    todo!()
}

/// Exercise 2. The text with more characters (not bytes); `left` when both have the same number.
#[must_use]
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    todo!()
}

/// Exercise 3. The part of `values` without the zeros at the start and at the end.
/// Return a slice of the input; do not build a `Vec`.
#[must_use]
pub fn trim_zeros(values: &[i32]) -> &[i32] {
    todo!()
}

/// Exercise 4. Replace each run of two or more spaces with one space.
/// Return `Cow::Borrowed` when the text already has no such run.
#[must_use]
pub fn squeeze_spaces(text: &str) -> Cow<'_, str> {
    todo!()
}

/// A whole percentage from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percent(u8);

/// The number that is not a percentage.
#[derive(Debug, PartialEq, Eq)]
pub struct OutOfRange(pub i64);

impl Percent {
    /// The number inside.
    #[must_use]
    pub fn value(self) -> u8 {
        self.0
    }
}

impl TryFrom<i64> for Percent {
    type Error = OutOfRange;

    /// Exercise 5. Accept 0 to 100; anything else is `Err(OutOfRange(value))`.
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        todo!()
    }
}

/// A log that can be written through a shared reference.
#[derive(Debug, Default)]
pub struct Log {
    lines: RefCell<Vec<String>>,
}

impl Log {
    /// Exercise 6. Add one line. Note that `self` is not `mut`.
    pub fn record(&self, line: &str) {
        todo!()
    }

    /// A copy of the lines, oldest first.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }
}

/// A list of numbers built from boxes.
#[derive(Debug)]
pub enum Chain {
    /// One value and the rest of the chain.
    Link(i64, Box<Chain>),
    /// The end.
    End,
}

impl Chain {
    /// Exercise 7. The sum of all values in the chain; 0 for `Chain::End`.
    #[must_use]
    pub fn sum(&self) -> i64 {
        todo!()
    }
}
