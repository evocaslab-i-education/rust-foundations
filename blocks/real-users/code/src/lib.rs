//! Exercises: what a web service needs before real users. Replace each `todo!()`.
//!
//! Check your work with `cargo test -p real-users -- --ignored`.
#![allow(
    unused_variables,
    unused_mut,
    clippy::unused_async,
    clippy::needless_pass_by_value,
    reason = "a `todo!()` body does not use its arguments"
)]

use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;

// A secret that cannot be logged.

/// The key of another service. It has no `Display`, and `expose` is the only way to the text.
pub struct ApiKey(String);

impl ApiKey {
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self(key.to_owned())
    }

    /// The text of the key, for the one place that sends it.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    /// Exercise 1. Write `ApiKey(..)`: the name of the type and nothing of the key, not its first
    /// characters and not its length.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// The settings of a program, safe to print as a whole.
#[derive(Debug)]
pub struct Settings {
    pub address: String,
    pub key: ApiKey,
}

// One id for each request, in the log and in the answer.

/// The header that carries the id of a request.
pub const ID_HEADER: &str = "x-request-id";

/// The longest id that the service takes from a client.
pub const MAX_ID_LENGTH: usize = 64;

/// Exercise 2. Choose the id of a request. Take `incoming` when it has 1 to [`MAX_ID_LENGTH`]
/// characters and each is an ASCII letter, a digit, `-` or `_`. Otherwise use `fresh()`; do not
/// call it when `incoming` is taken.
#[must_use]
pub fn choose_id(incoming: Option<&str>, fresh: impl FnOnce() -> String) -> String {
    todo!()
}

/// A new id: `req-1`, `req-2` and so on. A real service takes a random one, such as a UUID.
#[must_use]
pub fn new_id() -> String {
    static LAST: AtomicU64 = AtomicU64::new(0);
    format!("req-{}", LAST.fetch_add(1, Ordering::Relaxed) + 1)
}

/// The log of the service, kept in memory so that a test can read it.
#[derive(Debug, Clone, Default)]
pub struct Journal(Arc<Mutex<Vec<String>>>);

impl Journal {
    /// Add one line.
    ///
    /// # Panics
    ///
    /// If another thread panicked while it held the lock.
    pub fn write(&self, line: String) {
        self.0.lock().expect("no panic with the lock").push(line);
    }

    /// All lines so far.
    ///
    /// # Panics
    ///
    /// If another thread panicked while it held the lock.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.0.lock().expect("no panic with the lock").clone()
    }
}

/// Exercise 3. The middleware: choose the id (the header [`ID_HEADER`] of the request and
/// [`new_id`]), run `next`, write one line `id=<id> status=<code>` to the journal (the code is the
/// number, such as `404`) and set [`ID_HEADER`] of the answer to the same id. Every answer gets
/// both, an error too.
pub async fn track(State(journal): State<Journal>, request: Request, next: Next) -> Response {
    todo!()
}

/// A service with one route that works, one that fails, and [`track`] around both.
pub fn router(journal: Journal) -> Router {
    Router::new()
        .route("/readings", get(|| async { "[]" }))
        .route(
            "/broken",
            get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
        )
        .layer(middleware::from_fn_with_state(journal, track))
}

// Paging with a limit that the client cannot exceed.

pub const DEFAULT_LIMIT: usize = 20;
pub const MAX_LIMIT: usize = 100;

/// Exercise 4. How many items to answer with. Nothing asked: [`DEFAULT_LIMIT`]. Otherwise what was
/// asked, but at least 1 and at most [`MAX_LIMIT`].
#[must_use]
pub fn page_limit(requested: Option<usize>) -> usize {
    todo!()
}

/// One reading of a meter. Ids only grow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub id: u64,
    pub kwh: u32,
}

/// One part of the list, and the cursor of the next part.
#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    pub items: Vec<Reading>,
    /// The id of the last item of this page when more readings follow it, else `None`.
    pub next: Option<u64>,
}

/// Exercise 5. At most `limit` readings (at least 1) with an id above `after`; with `after` equal
/// to `None`, from the start. `readings` is sorted by id.
#[must_use]
pub fn page_after(readings: &[Reading], after: Option<u64>, limit: usize) -> Page {
    todo!()
}

// A retry that is safe to repeat.

/// Exercise 6. How long to wait after the failed attempt number `attempt` (from 0). The ceiling is
/// `base` doubled `attempt` times, but never above `cap`; the answer is that ceiling times
/// `fraction`, a random number from 0 to 1 (the jitter). No `attempt` may make it panic.
#[must_use]
pub fn backoff(attempt: u32, base: Duration, cap: Duration, fraction: f64) -> Duration {
    todo!()
}

/// Why a call to another service failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallError {
    /// It could not be reached or is busy: worth another try.
    Unavailable,
    /// No answer in time: worth another try.
    TimedOut,
    /// It understood and said no: the same request gets the same answer.
    Refused,
}

/// The rules of a retry.
#[derive(Debug, Clone, Copy)]
pub struct Policy {
    /// All tries, the first one included; at least 1.
    pub attempts: u32,
    /// How long one try may take.
    pub time_limit: Duration,
    pub base: Duration,
    pub cap: Duration,
}

/// Exercise 7. Call `call` until it works, at most `policy.attempts` times. A try that takes longer
/// than `policy.time_limit` counts as [`CallError::TimedOut`]. Between two tries sleep
/// [`backoff`] with a new `fraction()`. Do not try again after [`CallError::Refused`], and do not
/// sleep after the last try.
///
/// # Errors
///
/// The error of the last try.
pub async fn call_with_retry<T, F>(
    policy: &Policy,
    mut fraction: impl FnMut() -> f64,
    mut call: impl FnMut() -> F,
) -> Result<T, CallError>
where
    F: Future<Output = Result<T, CallError>>,
{
    todo!()
}

/// A reading that a client wants to store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewReading {
    pub meter: String,
    pub kwh: u32,
}

/// What happened to a request to store a reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded {
    /// Stored now, under this id.
    Created(u64),
    /// The same request again: nothing stored, this is the id of the first time.
    Replayed(u64),
    /// The key was used for another reading: nothing stored.
    KeyReused,
}

/// The stored readings and the keys that stored them.
#[derive(Debug, Default)]
pub struct Ledger {
    /// The reading with id 1 is the first.
    pub saved: Vec<NewReading>,
    /// Idempotency key to the reading and its id.
    pub keys: HashMap<String, (NewReading, u64)>,
}

/// The store, shared by all requests.
#[derive(Debug, Default)]
pub struct Book {
    pub ledger: Mutex<Ledger>,
}

impl Book {
    /// Exercise 8. Store `reading` once for each idempotency `key`. Two requests with one key can
    /// come at the same time: look and store under one lock.
    pub fn record(&self, key: &str, reading: NewReading) -> Recorded {
        todo!()
    }
}
