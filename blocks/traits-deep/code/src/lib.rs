//! Exercises of the deeper traits block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p traits-deep -- --ignored`.
#![allow(
    unused_variables,
    dead_code,
    clippy::needless_pass_by_value,
    reason = "a `todo!()` body does not read or consume its arguments and fields"
)]

use std::cmp::Ordering;
use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::ops::{Add, Mul};

/// A two-dimensional vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vector {
    /// Horizontal part.
    pub x: i32,
    /// Vertical part.
    pub y: i32,
}

impl Add for Vector {
    type Output = Vector;

    /// Exercise 1. Add two vectors part by part.
    fn add(self, other: Vector) -> Vector {
        todo!()
    }
}

impl Mul<Vector> for i32 {
    type Output = Vector;

    /// Exercise 2. `3 * vector`: both parts become three times as large.
    fn mul(self, vector: Vector) -> Vector {
        todo!()
    }
}

/// A task to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// Bigger numbers are more urgent.
    pub priority: u8,
    /// What to do.
    pub title: String,
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Task {
    /// Exercise 3. Sorting a list must put the highest priority first; tasks with equal priority
    /// are sorted by title, from A to Z.
    fn cmp(&self, other: &Self) -> Ordering {
        todo!()
    }
}

/// Labels of a note. The type is ours, so it may have its own `Display`; `Vec<String>` may not.
#[derive(Debug, Default)]
pub struct Tags(pub Vec<String>);

impl Display for Tags {
    /// Exercise 4. Every label with `#` in front, separated by one space: `#home #urgent`.
    /// Without labels the text is empty.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// A login name. `Ada`, `ada` and `ADA` are the same name.
#[derive(Debug, Clone)]
pub struct Login(pub String);

impl PartialEq for Login {
    /// Exercise 5. Equal when the lower case forms are equal, in any alphabet.
    fn eq(&self, other: &Self) -> bool {
        todo!()
    }
}

impl Eq for Login {}

impl Hash for Login {
    /// Exercise 6. Feed the name to `state`, so that a `HashSet` treats equal names as one.
    fn hash<H: Hasher>(&self, state: &mut H) {
        todo!()
    }
}
