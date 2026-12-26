# Testing and tooling

> **You need first:** [Traits and types](../traits/en.md).

Tests tell you the program still works; the tools around Cargo keep the code tidy and the dependencies under control.
The examples are in [`code/src/main.rs`](code/src/main.rs), and a documentation test is in
[`code/src/lib.rs`](code/src/lib.rs).

```bash
cargo run -p testing
cargo test -p testing
```

## Unit tests

Tests usually live next to the code, in a module that is compiled only for tests.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(2, 2), 4, "plain addition");
    }
}
```

`assert!`, `assert_eq!` and `assert_ne!` panic on failure; a panic fails the test. A test may return
`Result<(), E>`, so `?` works. `#[should_panic(expected = "...")]` expects a panic whose message contains the text.
Tests run in parallel by default, so they must not share files or global state; `cargo test -- --test-threads=1`
runs them one by one. `cargo test name` runs tests whose names contain `name`; `-- --nocapture` shows their output,
and `-- --ignored` runs the ignored ones.

## Integration tests

Files in `tests/` are each built as a separate crate that sees only the **public** API of the library. They check
that the parts work together and that the interface is usable. A binary crate cannot be imported this way, so keep
the logic in `src/lib.rs` and leave `main` thin.

## Documentation tests

A code block in a `///` comment of a library is compiled and run by `cargo test`, so examples cannot silently go
stale. Mark a block `no_run` to compile it only, `compile_fail` to assert that it must not compile, or `text` if it
is not Rust.

## Table tests

Many inputs for one rule need one test with a list of cases, not many copies of the test:

```rust
for (input, expected) in [("", 0), ("a b", 2)] {
    assert_eq!(count_words(input), expected, "input {input:?}");
}
```

The message tells you which case failed.

## Fakes through traits

Code that needs the clock, the network or an email server is hard to test. Put a trait at that boundary, write the
real implementation once, and give tests a fake that returns fixed values or records the calls. The logic is then
tested without the outside world. Keep the trait small, and test the real implementation separately.

## Property tests

Instead of a few examples, state a rule that holds for all inputs, such as `decode(encode(x)) == x`, and try many
generated inputs. Libraries such as `proptest` and `quickcheck` generate them and shrink a failing input to a small
one. A simple loop over a fixed seed already finds many edge cases.

> To check how a pilot handles a storm, nobody waits for real bad weather: you use a flight simulator where the
> instructor dials in the wind and the hour on command — that is a fake behind a trait, like a fake clock or
> `FakeMailer` in the example. A property test is like a rule that must hold for any garment: fold it and unfold it
> and you always get the same piece back (`decode(encode(x)) == x`), checked on hundreds of items rather than one
> shirt. Where the picture breaks: a simulator cannot copy every quirk of the real sky, so you still test the real
> implementation separately.

## Workspaces and features

A **workspace** holds several packages with one `Cargo.lock` and one `target` directory. `cargo test --workspace`
runs everything; `-p name` picks one package. `[workspace.dependencies]` keeps versions in one place.

A **feature** is an optional part of a package: `[features] verbose = []`, then `#[cfg(feature = "verbose")]`
or `cfg!(feature = "verbose")`. Features are additive: when two crates depend on one library, the features they ask
for are combined. So a feature must only add things. Check the combinations with `--no-default-features` and
`--all-features`.

## The tools

- `cargo fmt` formats the code; `cargo fmt --check` fails in CI when something differs.
- `cargo clippy` finds mistakes and unidiomatic code. The `pedantic` group is strict; a project can turn it on in
  `[lints]`. Silence one finding only with a reason: `#[expect(clippy::too_many_lines, reason = "...")]` warns
  when the finding it silences no longer appears.
- `cargo nextest run` is a faster test runner that gives each test its own process. It does not run documentation
  tests, so keep `cargo test --doc` as well.
- `cargo deny check` checks dependencies for known vulnerabilities (advisories), licences, banned or duplicate crates
  and allowed sources.

## Supply-chain basics

Every dependency, and everything it depends on, is code that runs on your machine; build scripts and procedural
macros run already at build time. So: add few crates, look at who maintains them and what they pull in (`cargo tree`),
commit `Cargo.lock`, build with `--locked` in CI, and check advisories regularly.

## Errors you will meet, and what they mean

- E0425 "cannot find function in this scope" inside `mod tests`: add `use super::*;` or import the item.
- E0603 "is private", or E0432 "unresolved import", in `tests/`: integration tests see only `pub` items of the
  library.
- E0369 or E0277 on `assert_eq!`: both values need `PartialEq` and `Debug`; derive them.
- A test that passes alone but fails with the others: two tests share a file, an environment variable or another
  piece of global state.

## What to test

Test behaviour through the interface, not the private steps, so that a rewrite does not break the tests. Cover the
edges: empty input, one item, the largest value, bad input. When you fix a bug, first write the test that fails
because of it; then the bug cannot come back unnoticed.

## Exercises

Solve the six tasks in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Read the tests in
`code/tests/exercises.rs` first: they use a fake clock, a recording notifier and a property check. Then run:

```bash
cargo test -p testing -- --ignored
```
