# Course design

## Blocks

Planned, in order: 01 basics, 02 ownership and memory, 03 traits and types, 04 idioms, 05 testing and tooling,
06 error handling, 07 ecosystem, 08 concurrency and async, 09 backend, 10 production service, 11 capstone.
A block is added to `course.yaml` when its first text lands. Block ids have no numbers: the order is the path's.

## Exercises

- Each block's crate (`blocks/<id>/code`) has `src/main.rs` with runnable examples and their tests, and
  `src/lib.rs` with the exercises.
- An exercise is a public function whose body is `todo!()`, with a doc comment that states the task.
- Its tests are in `tests/exercises.rs`, each marked `#[ignore = "exercise"]`. The gate and CI compile them but do not
  run them, so an unsolved exercise keeps the repo green.
- A student solves the function and runs `cargo test -p <id> -- --ignored`. The grade is the share of passing tests.
- Reference solutions are not in this repo (see the privacy rule in `AGENTS.md`).

## Checks

`just check` runs the hooks, `cargo test --workspace --locked` and the site build. A change to an exercise is
verified against a reference solution outside the repo before it lands.
