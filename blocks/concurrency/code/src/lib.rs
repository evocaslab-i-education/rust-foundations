//! Exercises of the concurrency block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p concurrency -- --ignored`.
#![allow(
    unused_variables,
    clippy::missing_panics_doc,
    reason = "a `todo!()` body does not read its arguments, and passing on a panic of a thread is fine here"
)]

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

/// Exercise 1. The sum of `cost(value)` over all `values`. The slice is cut into up to `parts` parts,
/// and each part is computed in a scoped thread of its own. `parts` is at least 1.
pub fn parallel_sum(values: &[u64], parts: usize, cost: impl Fn(u64) -> u64 + Sync) -> u64 {
    todo!()
}

/// Exercise 2. `work(value)` for each of the `values`, in the same order as `values`, computed by up to
/// `workers` threads that send their results through a `std::sync::mpsc` channel. `workers` is at
/// least 1.
pub fn parallel_map(values: &[u64], workers: usize, work: impl Fn(u64) -> u64 + Sync) -> Vec<u64> {
    todo!()
}

/// A counter of hits per key that threads can share by reference.
#[derive(Debug, Default)]
pub struct HitCounter {
    pub hits: Mutex<HashMap<String, u64>>,
}

impl HitCounter {
    /// Exercise 3. Add one hit for `key` and return the number of hits of that key so far.
    pub fn hit(&self, key: &str) -> u64 {
        todo!()
    }

    /// Exercise 4. The number of hits of all keys together.
    #[must_use]
    pub fn total(&self) -> u64 {
        todo!()
    }
}

/// Exercise 5. Run one job per delay **at the same time**: a job sleeps for its number of
/// milliseconds (`tokio::time::sleep`) and then yields it. Return the numbers in the order in which
/// the jobs finish. The whole call takes about as long as the longest delay.
pub async fn run_jobs(delays: &[u64]) -> Vec<u64> {
    todo!()
}

/// Exercise 6. The output of `work`, or `None` when it takes longer than `limit`.
pub async fn within<F: Future>(work: F, limit: Duration) -> Option<F::Output> {
    todo!()
}

/// Exercise 7. Collect the messages of `receiver` until the channel closes or `stop` is cancelled,
/// whichever comes first. Messages already waiting when `stop` is cancelled are not required.
/// Receiving changes the receiver, so write `mut receiver` in the signature.
pub async fn collect_until(receiver: mpsc::Receiver<u32>, stop: CancellationToken) -> Vec<u32> {
    todo!()
}
