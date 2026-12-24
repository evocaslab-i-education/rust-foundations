# Error handling

> **You need first:** [Testing and tooling](../testing/en.md).

Rust has no exceptions: an operation that can fail returns a value that says so. The examples are in
[`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p errors
cargo test -p errors
```

## `Result` and `?`

`Result<T, E>` is `Ok(T)` or `Err(E)`. It is marked `#[must_use]`: ignoring it gives a warning. The `?` operator
takes the value out of `Ok`, or returns the error from the function at once.

```rust
fn total(a: &str, b: &str) -> Result<i64, std::num::ParseIntError> {
    Ok(a.parse::<i64>()? + b.parse::<i64>()?)
}
```

Before returning, `?` converts the error with `From::from`, so a `From` implementation lets one function collect
several error types. When none exists you get E0277 ("`?` couldn't convert the error"). `?` also works on `Option`
in a function that returns `Option`. Useful helpers: `map_err`, `ok_or`, `ok_or_else`, `and_then`, `unwrap_or`,
`let ... else` and collecting an iterator of results into `Result<Vec<_>, _>`.

## Your own error type

A library usually has an `enum` with one variant per way to fail, so callers can `match` on it. It implements
`Debug`, `Display` and `std::error::Error`.

```rust
#[derive(Debug)]
enum AgeError { NotANumber(ParseIntError), TooBig(u32) }
impl std::fmt::Display for AgeError { /* a short message, lower case, no period */ }
impl std::error::Error for AgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { /* the cause */ }
}
```

## The source chain

`source()` returns the error that caused this one. A good error says what happened at its own level and leaves the
cause to `source`; a report walks the chain and prints "cannot load settings: bad port: the port is empty". Do not
also put the cause text into `Display`, or it appears twice.

## `thiserror` and `anyhow`

[`thiserror`](https://docs.rs/thiserror) writes the boilerplate for your own types:

```rust
#[derive(Debug, thiserror::Error)]
enum QuantityError {
    #[error("the quantity is not a number")]
    NotANumber(#[from] ParseIntError),   // From and source
    #[error("the quantity must be above zero")]
    Zero,
}
```

A field named `source` or marked `#[source]` or `#[from]` becomes the cause.

[`anyhow`](https://docs.rs/anyhow) is one error type for **applications**, which only report errors. Any
`std::error::Error` that is `Send + Sync + 'static` converts into `anyhow::Error` with `?`. Add what you were doing with `context` or
`with_context` (the closure runs only on failure), return early with `bail!` and `ensure!`, print with `{:#}` for
one line or `{:?}` for a list of causes, and look for a particular type with `downcast_ref`.

A common rule: libraries return a typed error (often with `thiserror`), binaries use `anyhow`. A library that returns
`anyhow::Error` forces its callers to downcast.

## When to panic

A panic is for a bug: a broken invariant, an index that "cannot" be out of range. Expected failures, such as a
missing file or bad input, are `Result`. `unwrap()` and `expect("why this cannot fail")` panic on `Err`; in tests
and small examples that is fine, in program logic use `?`. `Box<dyn Error>` is a quick alternative to `anyhow`
without context helpers.

## Exit codes

A program reports success with exit code 0. `fn main() -> Result<(), E>` prints an `Err` with `Debug` and exits with
code 1. A panic in the main thread exits with 101. To choose the code, return `std::process::ExitCode`:

```rust
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");   // errors go to standard error
            ExitCode::from(2)
        }
    }
}
```

`std::process::exit` also ends the program, but it runs no destructors, so buffered data can be lost.

## Errors you will meet, and what they mean

- E0277 "`?` couldn't convert the error to ...": there is no `From` from the error you have to the error you
  return. Add one, use `#[from]`, or `map_err`.
- E0277 "the `?` operator can only be used in a function that returns `Result` or `Option`": give the function a
  `Result` return type, also `main`.
- The warning "unused `Result` that must be used": handle it, or write `let _ = ...` and say why it may be ignored.
- An error that will not cross a thread: `Box<dyn Error>` is not `Send`. Write
  `Box<dyn Error + Send + Sync>`; `anyhow::Error` already requires both.

## Messages people can act on

Say what failed and on what: the file, the key, the line. Do not put passwords, tokens or whole input files into an
error message, because messages end up in logs. Handle an error once: either return it or report it, not both.

## Exercises

Solve the seven tasks in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Then run:

```bash
cargo test -p errors -- --ignored
```
