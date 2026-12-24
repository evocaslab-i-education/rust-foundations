# Self-check: basics

Answer in your own words before you open an answer.

## Why does `highest` return an `Option` and not just a tuple?

### Answer

With one reading, or an empty list, there is no period at all. A tuple with a zero would look like a real period,
while `None` says honestly that there is no answer and makes the caller handle that.

## What happens if you add a variant `Unknown` to `Use` and change nothing else?

### Answer

`report` does not compile (E0004), because its `match` must cover every variant. `highest` compiles: its `if let`
cares only about `Units`.

## `"Привіт".len()` is 12. Why not 6?

### Answer

`len()` counts UTF-8 bytes, and each Cyrillic letter here takes two. `chars().count()` counts the letters.

## How do `[u32; 3]`, `Vec<u32>` and `&[u32]` differ?

### Answer

An array has a fixed length, a vector can grow and owns its elements, and a slice is a view of a part of an array or a
vector and does not own them.

## Which lines of this block were a recipe?

### Answer

`collect()` while splitting the line and the arguments, `to_string()`, and `clone()` in `highest`. The last is
explained in the next block.
