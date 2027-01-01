//! Exercises of the container block: a small inspector that reads a Dockerfile. Replace each `todo!()`.
//!
//! Check your work with `cargo test -p container -- --ignored`.
//!
//! To keep it simple, every instruction stands on one line and in capital letters.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

pub mod meterbook;

/// Exercise 1. The part of the Dockerfile that becomes the finished image: from the last line that
/// begins with `FROM ` to the end. `None` if there is no such line.
#[must_use]
pub fn finished_stage(file: &str) -> Option<&str> {
    todo!()
}

/// Exercise 2. Does this `FROM` line always give the same image? Only if the image ends with
/// `@sha256:` and 64 hexadecimal digits. After `FROM` there may be options, which begin with `--`,
/// and after the image `AS <name>`.
#[must_use]
pub fn is_pinned(from: &str) -> bool {
    todo!()
}

/// Exercise 3. Does the finished image run its program as root? The last `USER` of the finished
/// stage decides; without one it is root. Root is called `root` or `0`, and a group may follow:
/// `0:0`. (An image may bring another user along. This inspector wants to see it written down.)
#[must_use]
pub fn runs_as_root(file: &str) -> bool {
    todo!()
}

/// Exercise 4. Does the program get `SIGTERM` itself? Only if the last `ENTRYPOINT` of the finished
/// stage is a list, `["program", "argument"]`, and the program in it is not a shell: `sh` or
/// `bash`, with or without a path such as `/bin/sh`.
#[must_use]
pub fn gets_sigterm(file: &str) -> bool {
    todo!()
}

/// Exercise 5. The names of all variables that carry a secret into the image: set by a line
/// `ENV NAME=value` or `ARG NAME=value`, or announced by `ARG NAME`, in any stage. A name is
/// suspicious if one of its parts between `_` is `PASSWORD`, `TOKEN`, `SECRET` or `KEY`.
#[must_use]
pub fn secrets(file: &str) -> Vec<&str> {
    todo!()
}

/// Exercise 6. The exit code of a health check. `status_line` is the first line of the answer, such
/// as `HTTP/1.1 200 OK`, or `None` if nobody answered. Docker knows 0 (healthy) and 1 (unhealthy).
/// Every status from 200 to 299 is healthy; what cannot be read is not.
#[must_use]
pub fn health_exit_code(status_line: Option<&str>) -> u8 {
    todo!()
}
