# Capstone project

> **You need first:** [Ecosystem](../ecosystem/en.md), [Idioms and type safety](../idioms/en.md).

In the capstone you build a program of your own, from idea to presentation. Pick something you would use: a
personal tool with a command line, or a small web service. Keep it small enough to finish. The example in
[`code/src/main.rs`](code/src/main.rs) is a "walking skeleton": the smallest program that works end to end.

```bash
printf 'add 5\nadd 7\ntotal\n' | cargo run -p capstone
cargo test -p capstone
```

## Start small

Before features, build one thin path through the whole program: input, rules, output, and a test of it. Then grow
it. The example shows a shape that stays testable:

- `parse` turns text into a typed request. It is the only place that looks at raw input.
- `apply` holds the rules and does no input or output.
- `run` is the shell: it reads from any `BufRead` and writes to any `Write`, so a test passes byte slices.

The [`code/src/lib.rs`](code/src/lib.rs) starter is the core of a task tracker. Solve it first, then replace it with
your own domain or grow it.

## Requirements

Your project must:

1. Have its own domain and data types (structs and enums), not only strings and numbers.
2. Take input from the outside (command line, HTTP or a file) and check it.
3. Handle expected errors with `Result` and a clear message. No `unwrap` on outside data.
4. Keep the rules separate from input and output.
5. Have tests of the rules and at least one test of a whole use.
6. Pass `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test`.
7. Keep its data between runs (a file or a database) if the idea needs it.
8. Have a `README.md`: what it does, how to run it, one example with its output.
9. Contain no secrets and no real personal data: use made-up examples.

## Milestones

| # | Milestone | Done when |
| --- | --- | --- |
| 1 | Idea | half a page: who uses it, three main actions, what you will **not** build |
| 2 | Skeleton | one action works end to end with a test, in git |
| 3 | Core | all main actions work, with tests for normal and bad input |
| 4 | Robust | errors have messages, data is saved, lints pass |
| 5 | Finish | README written, a fresh clone builds and tests, presentation ready |

Commit often, in small steps with a message that says why. Ask for feedback after milestones 2 and 3, when changes
are still cheap.

> Before carving railings and painting a bridge across a stream, you lay one sturdy plank from bank to bank and walk
> across it — that is a walking skeleton, one thin path from input to output with a test. Keeping the rules (apply)
> apart from reading and writing (run) is like a scoring rule that works the same whether scores arrive on paper or
> aloud. Where the picture breaks: a temporary plank is usually thrown away when a real bridge is built, while a thin
> tested path in code grows straight into the finished program.

## Review checklist

Use it on your own code before a reviewer does:

- Can a new person build and run it from the README alone?
- Do names say what things are? Is each function doing one thing?
- Is there a `clone` or an `unwrap` that hides a design problem?
- What happens with empty input, very long input, a missing file, a second run?
- Does a test fail if you break the main rule? Try it.
- Are dependencies few and each one justified?
- For a service: timeouts, size limits, health check and graceful shutdown (the block "A service for real
  users").

## Presentation

Ten minutes: the problem (1), a live demonstration (4), the design, with its types and module boundaries (3), one
hard bug or wrong turn and what you learned (2). Record a short terminal session as a backup in case the demo fails.

## Grading criteria

| Criterion | Points | Full marks |
| --- | --- | --- |
| It works | 30 | the main actions work on a fresh clone |
| Design | 20 | domain types, rules apart from input and output |
| Errors and input | 15 | bad input gives clear messages, no panics |
| Tests | 20 | rules and one whole use are covered, tests are readable |
| Docs and presentation | 15 | README and talk explain what and why |

## Exercises

Solve the six methods in [`code/src/lib.rs`](code/src/lib.rs): add, complete, list open tasks, save to JSON,
load from JSON and remove. Then run:

```bash
cargo test -p capstone -- --ignored
```
