//! The part that other crates build on: what a meter can count.

/// What comes through the pipe or the wire. More kinds may follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Utility {
    Electricity,
    Water,
    Gas,
}

mod private {
    pub trait Sealed {}
}

/// A model of a meter. Others may use this trait, but not implement it.
pub trait Model: private::Sealed {
    fn utility(&self) -> Utility;
}

/// The meter in the hall.
pub struct Hall;

impl private::Sealed for Hall {}

impl Model for Hall {
    fn utility(&self) -> Utility {
        Utility::Electricity
    }
}
