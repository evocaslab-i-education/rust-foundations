//! Exercises of the iterators block: the orders of a small shop. Replace each `todo!()` with your
//! code.
//!
//! Check your work with `cargo test -p iterators -- --ignored`.
#![allow(
    unused_variables,
    dead_code,
    reason = "a `todo!()` body does not read its arguments and fields"
)]

use std::collections::BTreeMap;
use std::hash::Hash;

/// One order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// Who ordered.
    pub customer: String,
    /// The price in cents.
    pub cents: u32,
    /// Whether the money has arrived.
    pub paid: bool,
}

/// Exercise 1. The customers of the orders that are not paid, in the order of the list.
#[must_use]
pub fn debtors(orders: &[Order]) -> Vec<&str> {
    todo!()
}

/// Exercise 2. The sum of the paid orders, in cents.
#[must_use]
pub fn income(orders: &[Order]) -> u32 {
    todo!()
}

/// Exercise 3. The amounts of a line such as `12, 5,7`: numbers between commas, spaces around them
/// allowed. The first word that is not a number is the error, without the spaces.
///
/// # Errors
///
/// The word that is not a number.
pub fn parse_amounts(line: &str) -> Result<Vec<u32>, String> {
    todo!()
}

/// Exercise 4. Add `fee` cents to every order that is not paid.
pub fn add_fee(orders: &mut [Order], fee: u32) {
    todo!()
}

/// Exercise 5. How many cents each customer has ordered in all, paid or not.
#[must_use]
pub fn by_customer(orders: &[Order]) -> BTreeMap<&str, u32> {
    todo!()
}

/// Exercise 6. The item that appears most often; the one that appears first in the list when
/// several are equally frequent. `None` for an empty list.
#[must_use]
pub fn most_common<T: Hash + Eq + Clone>(items: &[T]) -> Option<T> {
    todo!()
}

/// Counts down: `Countdown::new(3)` gives 3, 2, 1 and then nothing.
#[derive(Debug)]
pub struct Countdown {
    left: u32,
}

impl Countdown {
    /// A countdown that starts with `from`.
    #[must_use]
    pub fn new(from: u32) -> Self {
        Self { left: from }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    /// Exercise 7. The next number, or `None` after 1.
    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}
