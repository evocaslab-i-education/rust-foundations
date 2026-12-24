//! Exercises of the basics block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p basics -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

/// Exercise 1. The sum of the even numbers in `values`; 0 when there are none.
#[must_use]
pub fn sum_of_even(values: &[i64]) -> i64 {
    todo!()
}

/// Exercise 2. "Fizz" for a multiple of 3, "Buzz" for a multiple of 5, "`FizzBuzz`" for both,
/// otherwise the number itself as text.
#[must_use]
pub fn fizz_buzz(number: u32) -> String {
    todo!()
}

/// Exercise 3. The first word of `text` (words are separated by whitespace), or "" when there is none.
/// The result borrows from `text`: do not build a new `String`.
#[must_use]
pub fn first_word(text: &str) -> &str {
    todo!()
}

/// Exercise 4. The smallest and the largest value, or `None` for an empty slice.
#[must_use]
pub fn min_max(values: &[i32]) -> Option<(i32, i32)> {
    todo!()
}

/// A traffic light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    Red,
    Yellow,
    Green,
}

/// Exercise 5. The light that follows `light`: red, green, yellow, then red again.
#[must_use]
pub fn next_light(light: Light) -> Light {
    todo!()
}

/// Exercise 6. Join the words with one space between them. Take `words` by reference: the caller
/// keeps the list.
#[must_use]
pub fn sentence(words: &[String]) -> String {
    todo!()
}
