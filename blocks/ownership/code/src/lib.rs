//! Exercises of the ownership block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p ownership -- --ignored`.
#![allow(
    unused_variables,
    clippy::needless_pass_by_value,
    clippy::ptr_arg,
    reason = "a `todo!()` body does not read or change its arguments"
)]

/// Exercise 1. Take the list over, add the sum of its values at the end and give it back.
/// Do not clone the list. An empty list gets a 0.
#[must_use]
pub fn append_total(values: Vec<i64>) -> Vec<i64> {
    todo!()
}

/// Exercise 2. The part of `values` without the zeros at the start and at the end.
/// Return a slice of the input; do not build a `Vec`.
#[must_use]
pub fn trim_zeros(values: &[i32]) -> &[i32] {
    todo!()
}

/// Exercise 3. Add `title` to the end of the playlist, unless it is there already.
/// `true` when it was added.
pub fn add_song(playlist: &mut Vec<String>, title: &str) -> bool {
    todo!()
}

/// Exercise 4. Take the first song out of the queue and hand it to the caller,
/// without copying its text. The others keep their order. `None` for an empty queue.
pub fn take_next(queue: &mut Vec<String>) -> Option<String> {
    todo!()
}

/// Exercise 5. The title with the most characters (not bytes); the one listed first on a tie.
/// `None` for an empty list. The result borrows from `titles`: do not copy a title.
#[must_use]
pub fn longest_title(titles: &[String]) -> Option<&str> {
    todo!()
}
