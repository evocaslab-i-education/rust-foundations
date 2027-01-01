# Self-check: idioms and type safety

Answer in your own words before you open an answer.

## A function takes a `Day`. Why does it not check the day again?

### Answer

Because there is no way to get a wrong one. The field is private, and the only door, `parse`, has checked already.

## Why is the field of `Day` private, but that of `Units` public?

### Answer

Not every text is a day, so somebody has to check. But any number can be an amount of units. There the type only prevents
confusing it with something else.

## What would you lose with `type Units = u32;` instead of `struct Units(pub u32);`?

### Answer

The protection. `type` only gives a second name to the same type, and the compiler would still accept cents where units
belong.

## `show_months` lost its `Result`. Where did the errors go?

### Answer

To the edge: `load` reads and checks the file, `parse_command` checks the words. When `show_months` gets its readings,
nothing is left that could fail.

## A ticket is described by `paid: bool` and `cancelled: bool`. What is wrong with that?

### Answer

Four combinations are possible, also "paid and cancelled", and everybody has to guess what that means. An enum names only
the states that exist, each with its own data.

## A new variant is added to `Command`. Which is better, a `match` with `_` or without?

### Answer

Without. The compiler then refuses to build until every `match` handles the new command. With `_` it would silently be
treated like something else.
