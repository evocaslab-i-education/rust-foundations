//! Exercises of the tooling block: replace each `todo!()` with your code.
//!
//! Each one is a small piece of what Cargo and the tools around it do for you.
//! Check your work with `cargo test -p tooling -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::collections::BTreeSet;

/// A version such as `1.4.2`: the numbers from left to right.
pub type Version = (u32, u32, u32);

/// Exercise 1. Whether Cargo may take the version `offered` when `Cargo.toml` asks for `wanted`,
/// written in full as in `rand = "0.10.5"`. It must not be older, and the first number of
/// `wanted` that is not 0 must be the same, with everything to the left of it.
#[must_use]
pub fn may_take(wanted: Version, offered: Version) -> bool {
    todo!()
}

/// What one crate asks of a library that it uses.
#[derive(Debug, Clone)]
pub struct Request {
    /// `false` when it says `default-features = false`.
    pub default_features: bool,
    /// The names in `features = [...]`.
    pub features: Vec<String>,
}

/// Exercise 2. The features with which Cargo builds a library that several crates use.
/// `defaults` are the features of the library that are on by default.
#[must_use]
pub fn features_to_build(defaults: &[&str], requests: &[Request]) -> BTreeSet<String> {
    todo!()
}

/// Exercise 3. What changed between two `Cargo.lock` files, given as pairs of a name and a
/// version. One line for each change, sorted by name: `+ name 1.0.0` for a new crate,
/// `- name 1.0.0` for one that is gone, `name 1.0.0 -> 1.1.0` for another version.
#[must_use]
pub fn lock_changes(old: &[(&str, &str)], new: &[(&str, &str)]) -> Vec<String> {
    todo!()
}

/// Exercise 4. A test failed for the number `found`. Find the smallest number for which it fails.
/// When it fails for some number, it fails for every larger one too. Call `fails` at most 40 times,
/// however large `found` is.
pub fn smallest_failing(found: u32, fails: impl Fn(u32) -> bool) -> u32 {
    todo!()
}
