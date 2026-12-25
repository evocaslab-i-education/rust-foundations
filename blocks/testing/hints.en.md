# Hints: testing and tooling

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `slug`

### Hint 1

Think of the title as words separated by everything that is not a letter or a digit.

### Hint 2

`split` accepts a closure that says which characters separate. `char::is_alphanumeric` knows Cyrillic letters too.

### Hint 3

Two separators in a row give empty pieces. Remove them before you join, then there is no `-` at either end.

## Exercise 2: `greeting`

### Hint 1

Ask the clock once, then decide between three texts.

### Hint 2

A `match` can use inclusive ranges as patterns, and `_` covers everything else.

## Exercise 3: `warn_low_stock`

### Hint 1

For each item you need two decisions: is it low, and what does the warning say? What do you return at the end?

### Hint 2

`format!` builds the message and `notify` takes it as `&str`.

### Hint 3

Count only the warnings you sent. "Fewer than `minimum`" does not include `minimum` itself.

## Exercise 4: `encode`

### Hint 1

Walk over the characters. For each one there are two cases: it continues the last run, or it starts a new one.

### Hint 2

`Vec::last_mut` gives a mutable reference to the last run, if there is one.

### Hint 3

Count characters, not bytes: `chars()` gives whole characters such as `ї`.

## Exercise 5: `decode`

### Hint 1

Each pair says which character to write and how many times.

### Hint 2

An iterator can repeat one value a given number of times, and a `String` can be extended or collected from
characters.

## Exercise 6: `page_range`

### Hint 1

Handle the two special cases first. Then only two numbers are needed: where the page starts and where it ends.

### Hint 2

The start is the number of items on all pages before this one. Neither the start nor the end may go past `total`.

### Hint 3

The test uses `usize::MAX`. Look for the `saturating_` methods: they stop at the largest value instead of
overflowing.
