//! Exercises of the auth block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p auth -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::collections::HashMap;
use std::fmt;

pub mod meterbook;

/// The code that opens a parcel locker: 20 random characters, which the customer gets as a QR code.
/// So nobody can guess it, and a fast digest is good enough for it.
pub struct PickupCode(pub String);

impl fmt::Debug for PickupCode {
    /// Exercise 1. Write `PickupCode(hidden)`, so that the code never gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 2. The key in the header `Locker-Key <key>`. The scheme may be written in capital or small
/// letters. `None` for another scheme, for an empty key and for a key with a space in it.
#[must_use]
pub fn key_in_header(header: &str) -> Option<&str> {
    todo!()
}

/// Exercise 3. The SHA-256 digest of the code as 64 small hexadecimal digits: what the database keeps.
#[must_use]
pub fn code_digest(code: &PickupCode) -> String {
    todo!()
}

/// Somebody whose key was good.
#[derive(Debug, Clone, PartialEq)]
pub enum User {
    /// Sees and opens only their own parcels.
    Customer(String),
    /// Sees every parcel and opens none.
    Support,
}

/// A parcel in a locker.
#[derive(Debug, PartialEq)]
pub struct Parcel {
    pub number: u32,
    pub owner: String,
    pub locker: u32,
}

/// Why a request is refused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Refusal {
    /// 401: we do not know who is asking.
    WhoAreYou,
    /// 403: we know you, and you may not do this.
    NotAllowed,
    /// 404: there is no such parcel, or it is somebody else's. The answer is the same.
    NotFound,
}

/// Exercise 4. The parcel that `user` wants to see. A customer gets only their own ones. For any other
/// number the answer is [`Refusal::NotFound`], so that nobody learns which numbers exist.
///
/// # Errors
///
/// [`Refusal::WhoAreYou`] without a user, whatever the number is; else [`Refusal::NotFound`].
pub fn see<'a>(
    user: Option<&User>,
    parcels: &'a [Parcel],
    number: u32,
) -> Result<&'a Parcel, Refusal> {
    todo!()
}

/// Exercise 5. The locker to open for `user`. The rules of exercise 4 come first.
///
/// # Errors
///
/// As in exercise 4, and [`Refusal::NotAllowed`] when support asks for a parcel that exists.
pub fn open_locker(user: Option<&User>, parcels: &[Parcel], number: u32) -> Result<u32, Refusal> {
    todo!()
}

/// How many wrong codes one locker takes before it stops listening.
pub const MAX_WRONG: u32 = 3;
/// For how many seconds it then does not listen.
pub const PAUSE: u64 = 60;

/// Counts wrong codes, for each locker on its own.
#[derive(Debug, Default)]
pub struct Attempts {
    /// For each locker: how many wrong codes in a row, and when the last one came.
    pub wrong: HashMap<u32, (u32, u64)>,
}

impl Attempts {
    /// Exercise 6. May somebody try a code at the time `now` (in seconds)? No, if the last
    /// [`MAX_WRONG`] codes were wrong and since the last one fewer than [`PAUSE`] seconds have passed.
    #[must_use]
    pub fn may_try(&self, locker: u32, now: u64) -> bool {
        todo!()
    }

    /// Exercise 7. Write down how a try at the time `now` ended. A right code clears the count. After a
    /// pause the count begins anew, so the first wrong code then counts as one.
    pub fn note(&mut self, locker: u32, now: u64, right: bool) {
        todo!()
    }
}
