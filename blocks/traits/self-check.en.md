# Self-check: traits and types

Answer in your own words before you open an answer.

## What is the difference between `&self`, `&mut self` and `self` in a method?

### Answer

The same as for any parameter. `&self` borrows the value to read it, `&mut self` borrows it to change it, and `self`
takes it: after the call the caller no longer has it (unless the type is `Copy`).

## A new price needs a monthly fee. Which functions of `main.rs` change, and which do not?

### Answer

You write a new struct in `price.rs` with `impl Price for ...`, and `parse_price` learns to read it. `total`,
`print_cost` and `show_cost` stay as they are: they ask only for the trait.

## Why could `show_cost` not keep `Flat` and `Steps` in one `Vec` without `Box<dyn Price>`?

### Answer

All items of a `Vec` have one type and one size. `Flat` and `Steps` are two types with different sizes. A box is a
pointer, always of the same size, and `dyn Price` says only what the value inside can do.

## Inside `fn print_cost<P: Price>(..., price: &P)`, can you read `price.cents`?

### Answer

No. The function knows only what the bound promises, and `Price` promises methods, not fields. `Steps` has no `cents`
at all, and the function must work for it too.

## Why is `Money` better than a plain `u64`, although it holds the same number?

### Answer

The compiler tells it apart from units and other numbers, so you cannot add them by mistake or pass one for the other.
And it knows how to show itself: `36.40`, not `3640`.

## When is a trait too much?

### Answer

When only one type would have it. Then plain methods are shorter and easier to read; you can turn them into a trait on
the day the second type appears.
