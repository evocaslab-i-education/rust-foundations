# Course design

## Blocks

The course is moving to one small program that grows, Meterbook (household meter readings):
[build first](design/build-first.md) has the target map. Today's order is the `standard` path: intro, basics,
ownership and memory, error handling, a first web service, traits and types, iterators, ownership deeper,
traits deeper, errors deeper,
testing, idioms, ecosystem, tooling, idioms deeper, backend, concurrency and async, who may do what, production service, a container, a release, capstone. The `quick-start` path
stops after the first web service, `full-service` goes to a released service without the other deep dives, and `no-web` leaves out the server. A block is added to `course.yaml` when its first text lands. Block ids have no
numbers: the order is the path's.

Built in the new shape: `intro`, `basics`, `ownership`, `ownership-deep`, `errors`, `errors-deep`, `web-first`, `traits`,
`iterators`, `testing`, `tooling`, `idioms`, `idioms-deep`, `ecosystem`, `backend`, `concurrency`, `auth`, `service`, `container`, `release`, `capstone`. Such a block has, in this order: run it, predict, build in shown steps, break it, your turn, check yourself, go deeper. Its hints and self-check are separate
pages, `hints.<lang>.md` and `self-check.<lang>.md`, that the text links to.

## Exercises

- Each block's crate (`blocks/<id>/code`) has `src/main.rs` with runnable examples and their tests, and
  `src/lib.rs` with the exercises. In a block of the new shape `src/main.rs` is the finished program of the block,
  `examples/stepN.rs` the program after each build step (with tests), and the exercises are on another subject.
- An exercise is a public function whose body is `todo!()`, with a doc comment that states the task.
- Its tests are in `tests/exercises.rs`, each marked `#[ignore = "exercise"]`. The gate and CI compile them but do not
  run them, so an unsolved exercise keeps the repo green.
- A student solves the function and runs `cargo test -p <id> -- --ignored`. The grade is the share of passing tests.
- Reference solutions are not in this repo (see the privacy rule in `AGENTS.md`).

## Checks

`just check` runs the hooks, `cargo test --workspace --locked` and the site build. A change to an exercise is
verified against a reference solution outside the repo before it lands.
