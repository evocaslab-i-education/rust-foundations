//! Exercises of the traits block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p traits -- --ignored`.
#![allow(
    unused_variables,
    clippy::needless_pass_by_value,
    reason = "a `todo!()` body does not read or consume its arguments"
)]

use std::cmp::Ordering;
use std::fmt::{self, Display};
use std::hash::Hash;
use std::ops::Add;

/// Exercise 1. The largest value of `values`, or `None` when the slice is empty.
#[must_use]
pub fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> {
    todo!()
}

/// A flat figure.
pub trait Figure {
    /// The area of the figure.
    fn area(&self) -> f64;
}

/// A rectangle.
pub struct Rectangle {
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl Figure for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// A right triangle given by its two legs.
pub struct RightTriangle {
    /// First leg.
    pub base: f64,
    /// Second leg.
    pub height: f64,
}

impl Figure for RightTriangle {
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
}

/// Exercise 2. The sum of the areas of figures of different types; 0.0 for none.
#[must_use]
pub fn total_area(figures: &[Box<dyn Figure>]) -> f64 {
    todo!()
}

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

    /// Exercise 3. Add two vectors part by part.
    fn add(self, other: Vector) -> Vector {
        todo!()
    }
}

/// An amount of money in kopiykas (1/100 of a hryvnia).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money(pub u64);

impl Display for Money {
    /// Exercise 4. Show the amount as `12.05 UAH`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
    /// Exercise 5. Sorting a list must put the highest priority first; tasks with equal priority
    /// are sorted by title, from A to Z.
    fn cmp(&self, other: &Self) -> Ordering {
        todo!()
    }
}

/// Exercise 6. The item that occurs most often, or `None` for an empty slice. When several items
/// occur the same number of times, return the one that appears first in the slice.
#[must_use]
pub fn most_common<T: Hash + Eq + Clone>(items: &[T]) -> Option<T> {
    todo!()
}
