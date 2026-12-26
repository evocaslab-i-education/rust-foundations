# Self-check: ecosystem

Answer in your own words before you open an answer.

## What do you look at before you add a crate?

### Answer

Whether you need it at all, whether somebody still looks after it, who uses it, how good its documentation is, and what it brings along.

## A type of a crate does not implement `Serialize`, although the documentation shows it. What do you check first?

### Answer

Its features. A part of a crate is compiled only when somebody switches it on in `Cargo.toml`.

## Where does the program check that `--from` is a real day?

### Answer

Nowhere in your own code. The field has the type `Date`, so `clap` lets `jiff` read the text and reports the error.

## Why is `units` an `Option` and not simply 0 when the meter was changed?

### Answer

0 would say that nothing was used. That is wrong, and whoever gets the file could not tell the two apart.

## When does CSV need a crate of its own?

### Answer

As soon as a value can contain a comma, a quotation mark or a line break. Then there are rules for it that one easily gets wrong.
