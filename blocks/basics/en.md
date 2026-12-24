# Basics

> **You need first:** [Intro](../intro/en.md).

Values, types, functions and control flow: enough Rust to write small programs. The examples are in
[`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p basics
cargo test -p basics
```

## Variables

`let` binds a value to a name. A variable cannot change unless you write `let mut`. Declaring the same name again
with `let` makes a new variable (shadowing), which may have another type.

## Types

- Numbers: `i32`, `u32`, `i64`, `usize`, `f64`. Also `bool` and `char`.
- A tuple holds a fixed set of values of different types: `(i32, bool)`.
- An array has a fixed length, `[i32; 3]`; a `Vec<i32>` can grow.
- A slice, `&[i32]`, is a view into an array or a vector. It does not own the values.

The compiler infers most types. Function signatures must name them.

## Text

`String` owns its text and can grow. `&str` is a borrowed view of text. Both are UTF-8, so `len()` counts bytes,
not letters: `"Привіт".len()` is 12, and `chars().count()` is 6.

## Functions and expressions

The last expression of a block, written without `;`, is its value. That is why `if` can return a value and most
functions do not need `return`.

## Structs, enums and `match`

A `struct` groups named fields. An `enum` is one of several variants, and each variant may carry data. `match` must
cover every variant: add a variant and the compiler shows each place to update.

`Option<T>` is an enum for "maybe a value": `Some(value)` or `None`. Rust has no `null`.

## Moves and borrowing

Passing a `String` to a function moves it: the old name cannot be used any more. Passing `&text` only borrows it,
so the caller keeps it. A function that needs the value back can take it and return it. The next blocks look at
ownership closely.

## Exercises

Solve the six functions in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Then run:

```bash
cargo test -p basics -- --ignored
```
