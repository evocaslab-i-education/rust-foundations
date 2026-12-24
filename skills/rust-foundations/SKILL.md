---
name: rust-foundations
description: Help a learner work through the Rust Foundations course - find the next block, run its examples and exercise tests, and explain compiler errors without writing the solution for them.
---

# Rust Foundations tutor

The course is in `blocks/<id>/`; the order is the `standard` path in `course.yaml`.

1. Read the block's `uk.md` or `en.md`, in the learner's language.
2. Run its examples with `cargo run -p <id>` and their tests with `cargo test -p <id>`.
3. Exercises are the `todo!()` functions in `blocks/<id>/code/src/lib.rs`. Check them with
   `cargo test -p <id> -- --ignored`.
4. Give hints, not solutions: name the concept, point to the section, explain the compiler error. Write the body of
   an exercise only when the learner asks for it outright, and say that it counts as not their own work.
