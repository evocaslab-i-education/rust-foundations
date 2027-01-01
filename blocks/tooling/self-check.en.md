# Self-check: tooling

Answer in your own words before you open an answer.

## A library has a feature `small` that removes a function. What goes wrong?

### Answer

If one crate in a program asks for `small` and another needs the function, the library is still built only once, with
`small`. The second crate no longer compiles, though its author changed nothing.

## What does a property test find that your table of cases does not?

### Answer

Cases you did not think of. In return it needs a rule that holds for **all** inputs, and that is often harder to find
than an example. The table still shows best what is meant.

## A property test fails. Is the program wrong?

### Answer

Not always. As with the two short periods, the rule itself may be wrong. The smallest case helps you decide: work it out
by hand.

## `Cargo.toml` says `"0.3.1"`, and `0.4.0` is out. Does `cargo update` take it?

### Answer

No. With 0 in front, the second number is the one that says "this breaks something". You change `Cargo.toml` yourself and
read what has changed.

## Your code has not changed for a month. Why check the dependencies again?

### Answer

Because the list of known holes has changed. What was fine a month ago may have a report today.
