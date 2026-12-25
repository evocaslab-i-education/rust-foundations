//! Exercises of the intro block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p intro -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

/// Exercise 1. The change, in cents, when something costs `price` and you pay `paid`.
/// `None` when `paid` is less than `price`.
#[must_use]
pub fn change(price: u32, paid: u32) -> Option<u32> {
    todo!()
}

/// Exercise 2. The same from text, as a message:
/// "change 15" for `("85", "100")`, "not enough money" when the payment is too small,
/// "not a number" when a text is not a whole number.
#[must_use]
pub fn change_message(price: &str, paid: &str) -> String {
    todo!()
}

/// Exercise 3. The minutes from one time of a day to a later time of the same day.
/// Hours are 0 to 23 and minutes 0 to 59. `None` when a time is outside these limits
/// or the end is earlier than the start.
#[must_use]
pub fn minutes_between(
    from_hour: u32,
    from_minute: u32,
    to_hour: u32,
    to_minute: u32,
) -> Option<u32> {
    todo!()
}

/// Exercise 4. What is left of `budget` after you pay `first` and then `second`, all in cents.
/// `None` when the budget is not enough for both.
#[must_use]
pub fn buy_two(budget: u32, first: u32, second: u32) -> Option<u32> {
    todo!()
}
