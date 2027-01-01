# Self-check: iterators and closures

Answer in your own words before you open an answer.

## You write `readings.iter().map(to_line);` and nothing happens. Why?

### Answer

`map` only describes the work. Values move when something asks for them: a `for`, `collect`, `sum` or another method that
ends the chain. The compiler warns about such a line.

## Why does the closure in `total` compile, although `price` is not among its parameters?

### Answer

A closure may use the variables around it; here it borrows `price`. An ordinary `fn` sees only its parameters.

## What does `collect` return when the third of five lines is damaged?

### Answer

With the type `Result<Vec<_>, _>` it returns the `Err` of the third line. The fourth and fifth are not even looked at.

## When do you write `for x in &list`, and when `for x in list`?

### Answer

With `&` when the list is needed later: the loop borrows. Without it when you want the values themselves and are done
with the list: the loop uses it up.

## Why does `by_month` have a `for` and not a chain?

### Answer

It changes one table over and over, and a loop shows that plainly. A chain is at its best when each value goes through
the steps on its own.

## What changes if you replace `BTreeMap` with `HashMap` in `by_month`?

### Answer

The sums stay the same, but the months come out in a random order that differs on every run. You would have to sort them
before printing, and a test that compares the output could fail now and then.
