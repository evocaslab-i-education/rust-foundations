# Self-check: testing

Answer in your own words before you open an answer.

## Why does `report` return lines and not print them?

### Answer

A test can compare a value, but it cannot see the screen. Besides, the same lines can now go somewhere else, to a file
or a web page.

## All tests are green. Does that mean the program has no mistakes?

### Answer

No. It means that the cases you thought of work. Break a rule on purpose: if everything stays green, that rule has no
test.

## When does a test belong in `mod tests`, and when in `tests/`?

### Answer

In `mod tests` when it checks one rule, also a private one. In `tests/` when it uses the library or the program as
others would, through what is `pub`.

## Why is `FixedClock` in the test and `SystemClock` in `main.rs`, and neither in the library?

### Answer

The library only says what it needs: somebody who knows today's day. Who that is, the caller decides: the program gives
the real clock, the test a fixed one.

## A test fails about once in twenty runs. What do you suspect first?

### Answer

That it shares something with another test (a file, a folder, an environment variable) or depends on the time or on the
order of a `HashMap`. Tests run at the same time, so what they share changes under their hands.

## A user reports a wrong total. What do you write first?

### Answer

A test with this user's readings that fails now. Then you repair the program until it passes, and it stays as a guard.
