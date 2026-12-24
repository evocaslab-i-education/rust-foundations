//! Exercises of the idioms block: replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p idioms -- --ignored`.
#![allow(
    unused_variables,
    clippy::needless_pass_by_value,
    dead_code,
    reason = "a `todo!()` body does not read or consume its arguments and fields"
)]

use std::marker::PhantomData;

/// An email address that has been checked. The only way to get one is [`Email::parse`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    /// Exercise 1. Accept text with exactly one `@` that has at least one character on each side
    /// and no whitespace anywhere. Return `None` otherwise.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        todo!()
    }

    /// The address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The state of a post that can still be edited.
#[derive(Debug)]
pub struct Draft;

/// The state of a post that everyone can read.
#[derive(Debug)]
pub struct Published;

/// A post whose state is part of its type.
#[derive(Debug)]
pub struct Post<State> {
    lines: Vec<String>,
    state: PhantomData<State>,
}

impl Post<Draft> {
    /// An empty draft.
    #[must_use]
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            state: PhantomData,
        }
    }

    /// Exercise 2. Add a line at the end and give the draft back.
    #[must_use]
    pub fn add_line(self, line: impl Into<String>) -> Self {
        todo!()
    }

    /// Exercise 3. Turn the draft into a published post with the same lines.
    #[must_use]
    pub fn publish(self) -> Post<Published> {
        todo!()
    }
}

impl Default for Post<Draft> {
    fn default() -> Self {
        Self::new()
    }
}

impl Post<Published> {
    /// The lines joined with a newline.
    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
}

/// A request that is ready to send.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    /// The address.
    pub url: String,
    /// The headers, in the order they were added.
    pub headers: Vec<(String, String)>,
    /// How many times to try again.
    pub retries: u8,
}

/// Collects the parts of a [`Request`].
#[derive(Debug, Default)]
pub struct RequestBuilder {
    url: String,
    headers: Vec<(String, String)>,
    retries: Option<u8>,
}

impl RequestBuilder {
    /// A builder for `url`.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            ..Self::default()
        }
    }

    /// Add a header.
    #[must_use]
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Set the number of retries.
    #[must_use]
    pub fn retries(mut self, retries: u8) -> Self {
        self.retries = Some(retries);
        self
    }

    /// Exercise 4. Build the request, or `None` when the address is empty.
    /// Without a call to [`RequestBuilder::retries`] the number of retries is 3.
    #[must_use]
    pub fn build(self) -> Option<Request> {
        todo!()
    }
}

/// Lines waiting to be written.
#[derive(Debug, Default)]
pub struct Buffer {
    /// The waiting lines, oldest first.
    pub lines: Vec<String>,
    /// How many times the buffer was flushed with something in it.
    pub flushes: u32,
}

impl Buffer {
    /// Exercise 5. Give back all waiting lines and leave the buffer empty, without cloning them.
    /// Count the flush only when there was at least one line.
    pub fn flush(&mut self) -> Vec<String> {
        todo!()
    }
}

/// A job that walks through its steps.
#[derive(Debug, PartialEq, Eq)]
pub enum Job {
    /// Not started yet.
    Queued(Vec<String>),
    /// Working on `current`; `rest` are still to do, in order.
    Running {
        /// The step in work.
        current: String,
        /// The steps after it.
        rest: Vec<String>,
    },
    /// Nothing left.
    Done,
}

impl Job {
    /// Exercise 6. Move to the next step. A queued job starts its first step, a running job takes
    /// the next one from `rest`; with nothing left the job is `Done`, and `Done` stays `Done`.
    /// Do not clone the steps.
    pub fn advance(&mut self) {
        todo!()
    }
}

/// Exercise 7. Every word in capital letters with a `!` at the end, in the same order.
#[must_use]
pub fn shout_all(words: impl IntoIterator<Item = impl AsRef<str>>) -> Vec<String> {
    todo!()
}
