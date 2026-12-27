# Self-check: idioms, deeper

Answer in your own words before you open an answer.

## An order is read from a database and may be new, paid or sent. Typestate or enum?

### Answer

Enum. Which state it is, you only learn while the program runs. Typestate needs the state to be known when you write the
code.

## Why does `check` take `self` and not `&self`?

### Answer

So that the unchecked value is gone afterwards. With `&self` you would have both, and somebody could go on with the wrong
one.

## The compiler suggests `clone` for "cannot move out of `self.lines`". Why is that often the wrong advice?

### Answer

It compiles, but the old value stays where it was. If you wanted to empty the field, that is a bug, and you pay for a copy
as well. `mem::take` moves the value out and leaves an empty one.

## What does `impl Iterator` mean in a parameter, and what in a result?

### Answer

In a parameter the caller chooses the type, and each call may use another one. In a result the function chooses, and it is
always the same one type.

## Your own crate has an enum with `#[non_exhaustive]`. Do you need a `_` arm there?

### Answer

No. The attribute works only for other crates. In your own, leave `_` out, so that the compiler shows you every place that a
new variant concerns.
