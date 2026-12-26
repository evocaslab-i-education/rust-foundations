//! Exercises of the idioms block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p idioms -- --ignored`.
#![allow(
    unused_variables,
    clippy::needless_pass_by_value,
    dead_code,
    reason = "a `todo!()` body does not read or consume its arguments and fields"
)]

pub mod meterbook;

use std::fmt;

/// An email address that has been checked. The only way to get one is [`Email::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    /// Exercise 1. Accept text with exactly one `@` that has at least one character on each side
    /// and no whitespace anywhere. Return `None` otherwise.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        todo!()
    }

    /// The address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A seat in a cinema, `C12`: a row from `A` to `H` and a place from 1 to 20.
/// The only way to get one is [`Seat::parse`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    row: char,
    place: u8,
}

impl Seat {
    /// Exercise 2. Read a seat written exactly as [`Seat`] is shown: a capital letter and a number
    /// without a zero or a sign in front. `None` for anything else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        todo!()
    }
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.row, self.place)
    }
}

/// An amount of money.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cents(pub u32);

/// Time until the film begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hours(pub u32);

/// Exercise 3. What a guest gets back for a ticket: everything from 24 hours before the film on,
/// half (rounded down) from 2 hours on, nothing later.
#[must_use]
pub fn refund(paid: Cents, left: Hours) -> Cents {
    todo!()
}

/// A seat that somebody wants. Each state holds only what makes sense in it.
#[derive(Debug, PartialEq, Eq)]
pub enum Booking {
    /// Kept without money, up to and including this minute.
    Held { until: u32 },
    /// Paid, with the number of the receipt.
    Paid { receipt: String },
    /// Free again.
    Cancelled,
}

impl Booking {
    /// Exercise 4. The booking after somebody pays at the minute `now`. A held one becomes paid,
    /// or cancelled when it is too late. The other two stay as they are: the first receipt counts.
    #[must_use]
    pub fn pay(self, now: u32, receipt: String) -> Self {
        todo!()
    }
}

/// What the person at the counter typed.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// `book C12 C13`: at least one seat.
    Book(Vec<Seat>),
    /// `cancel C12`: exactly one seat.
    Cancel(Seat),
    /// `list`: nothing after it.
    List,
}

/// Why a line is not a command.
#[derive(Debug, PartialEq, Eq)]
pub enum CommandError {
    /// The first word is not a command, or the line is empty.
    Unknown,
    /// The number of words after the command is wrong.
    WrongCount,
    /// This word is not a seat.
    NotASeat(String),
}

/// Exercise 5. Read a line such as `book C12 C13`. The words are separated by spaces.
/// Check the number of words first, then the seats from left to right.
///
/// # Errors
///
/// Returns the reason when the line is not a command.
pub fn read_command(line: &str) -> Result<Command, CommandError> {
    todo!()
}
