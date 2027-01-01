//! Exercises of the service block: a help desk that gives out numbered tickets. Replace each `todo!()`.
//!
//! Check your work with `cargo test -p service -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::collections::VecDeque;
use std::sync::atomic::AtomicU64;
use std::time::Duration;

use tokio::task::JoinSet;

pub mod meterbook;

/// The settings of the service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub max_queue: usize,
    pub timeout: Duration,
}

/// A variable with a value that cannot be used; `name` is the variable.
#[derive(Debug, PartialEq, Eq)]
pub struct ConfigError {
    pub name: &'static str,
}

impl Config {
    /// Exercise 1. Read the settings through `lookup` (in a program: `std::env::var`).
    /// `TICKET_QUEUE__MAX_QUEUE` is a number from 1 to 10000, default 100.
    /// `TICKET_QUEUE__TIMEOUT_MS` is a number of milliseconds, at least 1, default 2000.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] with the name of the first bad variable, in the order above.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        todo!()
    }
}

/// Why a topic was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum TopicError {
    Empty,
    TooLong,
    /// A control character, such as a newline or a tab, inside the topic.
    Control,
}

/// Exercise 2. Trim the topic; it then needs 1 to 80 characters and no control characters.
/// Check in this order: empty, too long, control.
///
/// # Errors
///
/// The first problem found.
pub fn clean_topic(topic: &str) -> Result<&str, TopicError> {
    todo!()
}

/// A bounded first-in, first-out queue of tickets.
#[derive(Debug)]
pub struct Queue {
    pub capacity: usize,
    /// The number of the last ticket given out.
    pub last_number: u64,
    pub waiting: VecDeque<(u64, String)>,
}

impl Queue {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            last_number: 0,
            waiting: VecDeque::new(),
        }
    }

    /// Exercise 3. Add a ticket and return its number. Numbers start at 1 and are never reused.
    /// When the queue already holds `capacity` tickets, return `None` and change nothing.
    pub fn issue(&mut self, topic: &str) -> Option<u64> {
        todo!()
    }
}

/// What somebody asks about the health of the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    /// Is the process alive, or must it be restarted?
    Live,
    /// May new requests come here?
    Ready,
}

/// How the service is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    pub stopping: bool,
    pub database_answers: bool,
    pub queue_is_full: bool,
}

/// Exercise 4. The status code of the answer: 200 for yes, 503 for no. This code runs, so the
/// process is alive. New requests may come if nothing in `health` stands in their way.
#[must_use]
pub fn health_status(check: Check, health: Health) -> u16 {
    todo!()
}

/// Request counters shared by all requests.
#[derive(Debug, Default)]
pub struct Metrics {
    pub requests: AtomicU64,
    pub server_errors: AtomicU64,
}

impl Metrics {
    /// Exercise 5. Count one finished request; a status from 500 to 599 is also a server error.
    /// Many threads call this at the same time, and no request may get lost.
    pub fn record(&self, status: u16) {
        todo!()
    }

    /// Exercise 6. Two lines in this exact form, each ending with a newline:
    /// `requests_total N` and `server_errors_total M`.
    #[must_use]
    pub fn render(&self) -> String {
        todo!()
    }
}

/// Exercise 7. Shutdown: wait at most `limit` for all tasks of `tasks` to finish. Return `true`
/// when all of them did. When time runs out, abort the rest and return `false`; no task may still
/// be running after the call.
pub async fn drain(tasks: JoinSet<()>, limit: Duration) -> bool {
    todo!()
}
