//! Exercises of the testing block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p testing -- --ignored`.
#![allow(
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "a `todo!()` body does not read or consume its arguments"
)]

pub mod meterbook;

use std::ops::Range;

/// Degrees Celsius as degrees Fahrenheit, rounded towards zero. This one is solved: it shows a
/// documentation test.
///
/// ```
/// assert_eq!(testing::celsius_to_fahrenheit(100), 212);
/// assert_eq!(testing::celsius_to_fahrenheit(-40), -40);
/// ```
#[must_use]
pub fn celsius_to_fahrenheit(celsius: i32) -> i32 {
    celsius * 9 / 5 + 32
}

/// Exercise 1. A title as a part of a web address: lower case, the runs of letters and digits
/// joined with `-`, everything else dropped. "Hello, World!" becomes "hello-world".
#[must_use]
pub fn slug(title: &str) -> String {
    todo!()
}

/// Where the current hour comes from. A test gives its own.
pub trait Clock {
    /// The hour of the day, 0 to 23.
    fn hour(&self) -> u8;
}

/// Exercise 2. "Good morning" from 5 to 11 o'clock, "Good afternoon" from 12 to 17,
/// "Good evening" otherwise.
#[must_use]
pub fn greeting(clock: &impl Clock) -> &'static str {
    todo!()
}

/// Where warnings go.
pub trait Notifier {
    /// Report one warning.
    fn notify(&mut self, message: &str);
}

/// Exercise 3. Send one warning, `"low stock: <name>"`, for each item with fewer than `minimum`
/// units, in the order of the list. Return how many warnings were sent.
pub fn warn_low_stock(stock: &[(&str, u32)], minimum: u32, notifier: &mut impl Notifier) -> usize {
    todo!()
}

/// Exercise 4. Each run of equal characters as the character and the length of the run.
/// "aab" becomes `[('a', 2), ('b', 1)]`.
#[must_use]
pub fn encode(text: &str) -> Vec<(char, usize)> {
    todo!()
}

/// Exercise 5. The inverse of [`encode`]: `decode(&encode(text))` is `text` for every text.
#[must_use]
pub fn decode(runs: &[(char, usize)]) -> String {
    todo!()
}

/// Exercise 6. The positions of the items on page `page` (the first page is 1) when `total` items
/// are shown `per_page` at a time. A page after the last one is the empty range `total..total`;
/// page 0 or `per_page` 0 is `0..0`. Big numbers must not overflow.
#[must_use]
pub fn page_range(total: usize, page: usize, per_page: usize) -> Range<usize> {
    todo!()
}
