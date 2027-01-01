//! Exercises of the deeper ownership block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p ownership-deep -- --ignored`.
#![allow(
    dead_code,
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "a `todo!()` body reads no fields and does not read or consume its arguments"
)]

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Exercise 1. The text with more characters (not bytes); `left` when both have the same number.
#[must_use]
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    todo!()
}

/// Exercise 2. Replace each run of two or more spaces with one space.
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

    /// Exercise 3. Accept 0 to 100; anything else is `Err(OutOfRange(value))`.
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
    /// Exercise 4. Add one line, unless it is the same as the last one in the log. Note that `self`
    /// is not `mut`.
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
    /// Exercise 5. The sum of all values in the chain; 0 for `Chain::End`.
    #[must_use]
    pub fn sum(&self) -> i64 {
        todo!()
    }
}

/// Hands out the words of a text one after the other, without copying them.
#[derive(Debug)]
pub struct Words<'t> {
    rest: &'t str,
}

impl<'t> Words<'t> {
    /// Begin at the start of `text`.
    #[must_use]
    pub fn new(text: &'t str) -> Self {
        Words { rest: text }
    }

    /// Exercise 6. The next word, or `None` when there is none left. One or more spaces stand
    /// between words. The word borrows from the text, so it stays valid when `Words` is gone.
    pub fn next_word(&mut self) -> Option<&'t str> {
        todo!()
    }
}

/// A flat of a house in which all flats pay the same price.
#[derive(Debug)]
pub struct Tenant {
    /// What was used.
    pub units: u32,
    /// The price per unit, shared by the whole house.
    pub cents: Rc<Cell<u32>>,
}

/// Exercise 7. One tenant for each number in `units`. When somebody changes `cents` later, every
/// tenant pays the new price.
#[must_use]
pub fn house(units: &[u32], cents: &Rc<Cell<u32>>) -> Vec<Tenant> {
    todo!()
}
