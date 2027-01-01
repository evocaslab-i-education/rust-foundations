//! Exercises of the traits block: parcels and those who carry them. Replace each `todo!()` with
//! your code.
//!
//! Check your work with `cargo test -p traits -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::fmt;

/// A box to send. The sides are in centimetres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parcel {
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
    /// Depth.
    pub depth: u32,
    /// Weight in grams.
    pub grams: u32,
}

impl Parcel {
    /// Exercise 1. A parcel whose three sides are all `side`.
    #[must_use]
    pub fn cube(side: u32, grams: u32) -> Self {
        todo!()
    }

    /// Exercise 2. Pack the parcel in paper that is `paper` centimetres thick on every face and
    /// weighs `grams` in all. The parcel itself changes.
    pub fn wrap(&mut self, paper: u32, grams: u32) {
        todo!()
    }
}

impl fmt::Display for Parcel {
    /// Exercise 3. `30x20x10 cm, 1.250 kg`: width, height, depth, and the weight in kilograms with
    /// three digits after the point.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Someone who carries parcels.
pub trait Carrier {
    /// The name to show.
    fn name(&self) -> String;

    /// The price in cents, or `None` when this carrier does not take the parcel.
    fn price(&self, parcel: &Parcel) -> Option<u32>;

    /// Exercise 4. `<name>: <price> cents`, or `<name>: does not take it`.
    fn offer(&self, parcel: &Parcel) -> String {
        todo!()
    }
}

/// A bicycle courier: takes parcels up to `max_grams`, the limit included.
pub struct Bike {
    /// The heaviest parcel.
    pub max_grams: u32,
    /// The price of each started kilogram, in cents.
    pub per_kilogram: u32,
}

impl Carrier for Bike {
    fn name(&self) -> String {
        String::from("bike")
    }

    /// Exercise 5. A started kilogram counts as a whole one: 1 to 1000 grams are one kilogram,
    /// 1001 grams are two. A parcel that is too heavy is not taken.
    fn price(&self, parcel: &Parcel) -> Option<u32> {
        todo!()
    }
}

/// Exercise 6. The name of the carrier with the lowest price for this parcel; the one listed first
/// when prices are equal. `None` when nobody takes it.
#[must_use]
pub fn cheapest(carriers: &[Box<dyn Carrier>], parcel: &Parcel) -> Option<String> {
    todo!()
}

/// Exercise 7. The largest value of the list, or `None` when it is empty. It must work for every
/// type whose values can be compared and copied.
#[must_use]
pub fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> {
    todo!()
}
