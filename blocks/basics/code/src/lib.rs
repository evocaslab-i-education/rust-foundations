//! Exercises of the basics block: a table of race results. Replace each `todo!()`.
//!
//! Check your work with `cargo test -p basics -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

/// How a runner's race ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Finished, in this many seconds.
    Time(u32),
    DidNotFinish,
}

/// One line of the results.
#[derive(Debug, PartialEq, Eq)]
pub struct Finish {
    pub name: String,
    pub outcome: Outcome,
}

/// Exercise 1. Read a line of two words: a name, then the seconds or `dnf`.
/// `None` for any other line.
#[must_use]
pub fn parse_finish(line: &str) -> Option<Finish> {
    todo!()
}

/// Exercise 2. "ada: 754 s" for a finisher, "bo: did not finish" otherwise.
#[must_use]
pub fn describe(finish: &Finish) -> String {
    todo!()
}

/// Exercise 3. The name of the fastest finisher; the one listed first on a tie.
/// `None` when nobody finished.
#[must_use]
pub fn fastest(results: &[Finish]) -> Option<String> {
    todo!()
}

/// Exercise 4. The average time of the finishers in whole seconds, rounded down.
/// `None` when nobody finished.
#[must_use]
pub fn average_time(results: &[Finish]) -> Option<u32> {
    todo!()
}

/// Exercise 5. `times` are in order of arrival, so they never go down.
/// Return the gap between each two neighbours: `[60, 62, 70]` gives `[2, 8]`.
#[must_use]
pub fn gaps(times: &[u32]) -> Vec<u32> {
    todo!()
}
