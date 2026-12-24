# Self-check: ownership and memory

Answer in your own words before you open an answer.

## Why does the last line not compile?

```rust
let a = String::from("hi");
let b = a;
println!("{a}");
```

### Answer

`String` is not `Copy`, so `let b = a` moves the value: `b` is the owner now, and `a` cannot be used (E0382). Print `b`,
borrow with `let b = &a`, or clone when you need two independent texts.

## `let b = a` works for `i32` and both names stay usable. What is the difference?

### Answer

`i32` is `Copy`: the bits are duplicated and nothing on the heap has an owner to pass on. A `String` owns memory on the
heap; two owners would free it twice.

## When does a borrow end: at the closing brace or earlier?

### Answer

At its last use. That is why `add` can push a reading after the line where `last` is used for the last time.

## `highest` still returns a reference, and you call `add` between the call and the print. What happens?

### Answer

The program does not compile (E0502): the result is borrowed from `readings`, and `add` wants `&mut`. With the `clone`
back you would have your own day, and the program would build.

## Why does `add` take a `Reading` while `use_between` takes only `&Reading`?

### Answer

`add` keeps the reading in the list, so it has to own it. `use_between` only reads and does not need to take the value.

## Which lines of this block were a recipe?

### Answer

`collect()` for the arguments, `join(" ")` and `as_str()`: they are clear from the example, and more about them comes
later.
