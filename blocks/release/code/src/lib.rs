//! Exercises of the release block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p release -- --ignored`.
#![allow(
    unused_variables,
    clippy::unused_async,
    reason = "a `todo!()` body neither reads its arguments nor waits for anything"
)]

use sqlx::SqlitePool;

/// Exercise 1. May this change of the tables run while the old release still works with them?
///
/// `sql` is one statement; capital and small letters mean the same. Yes for a new table
/// (`CREATE TABLE`), a new index (`CREATE INDEX`) and a new column (`ALTER TABLE .. ADD COLUMN`).
/// But a column with `NOT NULL` also needs a `DEFAULT`: the old release gives it no value. Everything
/// else is a no: also `CREATE UNIQUE INDEX`, which can refuse what the old release writes.
#[must_use]
pub fn old_release_survives(sql: &str) -> bool {
    todo!()
}

/// Exercise 2. The migrations that a database has seen (`applied`) and a program does not know
/// (`known`), the smallest number first. If there are any, a newer release was here.
#[must_use]
pub fn from_a_newer_release(applied: &[i64], known: &[i64]) -> Vec<i64> {
    todo!()
}

/// Exercise 3. Which backups may go? The names look like `2026-03-01.db` and come in any order.
/// Keep the newest `keep` ones, and of every month the newest one as well. Return the others, the
/// oldest first.
#[must_use]
pub fn may_go(backups: &[&str], keep: usize) -> Vec<String> {
    todo!()
}

/// What to do with a release that has just started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Too early to say.
    Wait,
    /// It is well: leave it.
    Keep,
    /// Put the old one back.
    GoBack,
}

/// Exercise 4. Judge a new release. If it is not `ready`, go back. With fewer than 50 requests it is
/// too early to say. After that, go back if more than 2 in 100 requests failed.
#[must_use]
pub fn judge(ready: bool, requests: u32, failed: u32) -> Verdict {
    todo!()
}

/// Exercise 5. Compare a backup with the original: the days, in order, that are missing in `copy` or
/// have another value there. Both have a table `readings` with `day` (text) and `value` (a whole
/// number). What only the copy has does not matter.
///
/// # Errors
///
/// When one of the databases fails, for example because it has no such table.
pub async fn lost_days(
    original: &SqlitePool,
    copy: &SqlitePool,
) -> Result<Vec<String>, sqlx::Error> {
    todo!()
}
