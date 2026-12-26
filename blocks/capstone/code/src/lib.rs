//! A small starter for the capstone: the core of a task tracker. Replace each `todo!()`, then
//! reshape it into your own project.
//!
//! Check your work with `cargo test -p capstone -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use serde::{Deserialize, Serialize};

/// One task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

/// Why an operation was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TrackerError {
    #[error("a title must not be empty")]
    EmptyTitle,
    #[error("there is no task {0}")]
    NoSuchTask(u32),
}

/// The tasks in the order they were added.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tracker {
    pub tasks: Vec<Task>,
}

impl Tracker {
    /// Exercise 1. Add a task with the trimmed title and return its id. Ids start at 1; a new id
    /// is one more than the largest id in the list.
    ///
    /// # Errors
    ///
    /// [`TrackerError::EmptyTitle`] when nothing is left after trimming.
    pub fn add(&mut self, title: &str) -> Result<u32, TrackerError> {
        todo!()
    }

    /// Exercise 2. Mark the task done. Doing it twice is not an error.
    ///
    /// # Errors
    ///
    /// [`TrackerError::NoSuchTask`] when the id is unknown.
    pub fn complete(&mut self, id: u32) -> Result<(), TrackerError> {
        todo!()
    }

    /// Exercise 3. The tasks that are not done, in their order.
    #[must_use]
    pub fn open(&self) -> Vec<&Task> {
        todo!()
    }

    /// Exercise 4. The tracker as JSON text, ready to be saved to a file.
    ///
    /// # Errors
    ///
    /// Returns the serializer's error.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        todo!()
    }

    /// Exercise 5. The tracker read back from the text of [`Tracker::to_json`].
    ///
    /// # Errors
    ///
    /// Returns the parser's error for a broken text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        todo!()
    }

    /// Exercise 6. Remove the task with this id and return it. The other tasks keep their order.
    ///
    /// # Errors
    ///
    /// [`TrackerError::NoSuchTask`] when the id is unknown.
    pub fn remove(&mut self, id: u32) -> Result<Task, TrackerError> {
        todo!()
    }
}
