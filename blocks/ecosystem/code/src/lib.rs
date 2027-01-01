//! Exercises of the ecosystem block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p ecosystem -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::collections::BTreeMap;

use rand::Rng;
use serde::Deserialize;

pub mod meterbook;

/// Exercise 1. How often each word occurs. A word is a run of letters or digits; everything else
/// separates words. Count "Rust" and "rust" as the same word, stored in lower case.
#[must_use]
pub fn word_counts(text: &str) -> BTreeMap<String, usize> {
    todo!()
}

/// Why a duration could not be read.
#[derive(Debug, PartialEq, Eq)]
pub enum DurationError {
    /// The text is empty.
    Empty,
    /// A unit other than `h`, `m` or `s`, a unit without a number, or a number without a unit.
    BadFormat,
    /// The total does not fit in a `u64`.
    TooLarge,
}

/// Exercise 2. Read a duration such as "1h30m15s", "90s" or "2h" and return it in seconds.
/// Parts may repeat and come in any order.
///
/// # Errors
///
/// Returns [`DurationError`] when the text is empty, malformed or too large.
pub fn parse_duration(text: &str) -> Result<u64, DurationError> {
    todo!()
}

/// One entry of a to-do list in JSON.
#[derive(Debug, Deserialize)]
pub struct Todo {
    pub title: String,
    /// Absent in the JSON means "not done".
    #[serde(default)]
    pub done: bool,
}

/// Exercise 3. The titles of the tasks that are not done, in their order. The JSON is an array of
/// objects like [`Todo`].
///
/// # Errors
///
/// Returns the parser's error when the JSON is not such an array.
pub fn open_titles(json: &str) -> Result<Vec<String>, serde_json::Error> {
    todo!()
}

/// Exercise 4. The date `days` days after `date` (before it when `days` is negative), both
/// written as `2024-02-28`.
///
/// # Errors
///
/// Returns the date library's error for a date that does not exist or a result out of range.
pub fn add_days(date: &str, days: i64) -> Result<String, jiff::Error> {
    todo!()
}

/// The settings of a small server.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

/// Why the settings could not be loaded.
#[derive(Debug)]
pub enum ConfigError {
    /// The TOML text is broken, has an unknown key or a value of the wrong type.
    File(toml::de::Error),
    /// The port override is not a number from 0 to 65535.
    Port(String),
}

/// Exercise 5. Build the settings from layers. Start with the defaults (host "127.0.0.1", port
/// 8080), then apply the keys `host` and `port` of the TOML text, then apply `port_override` (as
/// read from an environment variable). Unknown keys in the TOML are an error.
///
/// # Errors
///
/// [`ConfigError::File`] for a bad TOML text, [`ConfigError::Port`] with the override text when it
/// is not a valid port.
pub fn load_config(file: &str, port_override: Option<&str>) -> Result<Config, ConfigError> {
    todo!()
}

/// Exercise 6. The days on which a subscription is paid: `start` itself and the same day of each of
/// the next months, `count` days in all, written as `2026-01-31`. If a month is too short, its last
/// day counts, and the month after it goes back to the day of `start`.
///
/// # Errors
///
/// Returns the date library's error for a date that does not exist or a result out of range.
pub fn payment_days(start: &str, count: i32) -> Result<Vec<String>, jiff::Error> {
    todo!()
}

/// Exercise 7. Pick `count` different names at random, using only `rng` for randomness. When
/// `count` is larger than the list, return every name. Look at `rand::seq::IndexedRandom`.
pub fn pick_winners<R: Rng + ?Sized>(names: &[String], count: usize, rng: &mut R) -> Vec<String> {
    todo!()
}
