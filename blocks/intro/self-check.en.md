# Self-check: intro

Answer in your own words before you open an answer.

## Why does `used` return `Option<u32>` and not 0 when the second reading is smaller?

### Answer

0 means "nothing was used", and that is the true answer for two equal readings. A smaller second reading means that
something is wrong. If both cases gave 0, the program would silently hide the mistake.

## What happens if you remove the `_` arm from the `match` on the two results?

### Answer

The program does not compile (E0004): `match` must cover every case, and the pairs with an `Err` would have no arm.
The mistake shows up before the program runs, not when someone types a word instead of a number.

## What does the program of step 3 print for `1340 1200` in the two kinds of build, and why do they differ?

### Answer

`cargo run` panics: the debug build checks for overflow. `cargo run --release` prints 4294967156: without the check
the number wraps around from the other end of the `u32` range.

## Which lines of this block were a recipe?

### Answer

Gathering the arguments (`env::args().skip(1).collect()`) and `parse::<u32>()`. The first is explained with lists,
the second with errors.
