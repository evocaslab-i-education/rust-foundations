# Hints: idioms and type safety

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `Email::parse`

### Hint 1

Write down every way the text can be wrong. There are few: the number of `@`, the two sides, and one kind of
character.

### Hint 2

`split_once` cuts a text at the first `@` and returns `None` when there is none. What must you still check about a
second `@`?

### Hint 3

`chars().any` with `char::is_whitespace` finds spaces anywhere. When everything passes, the tuple struct still
needs its own `String`.

## Exercise 2: `Seat::parse`

### Hint 1

There are two parts, the letter and the number. `chars().next()` gives the first character, if there is one.

### Hint 2

Be careful when you cut the text: a letter such as `Ї` has two bytes, and a cut in the middle of it panics.
`char::len_utf8` knows the length.

### Hint 3

`parse::<u8>()` also accepts `012` and `+1`. You already have a function that shows a seat the only right way. Compare
its result with the text you were given.

## Exercise 3: `refund`

### Hint 1

There are three cases, and the borders 24 and 2 belong to the better one each time.

### Hint 2

The numbers are inside the newtypes, at `.0`. The result has to be wrapped again.

## Exercise 4: `pay`

### Hint 1

A `match` on `self`. Which states does paying change, and which does it leave alone?

### Hint 2

An arm may have a condition: `Self::Held { until } if ...`. "Up to and including" means that the minute itself still
counts.

### Hint 3

For the states that stay, you can give `self` back as it is.

## Exercise 5: `read_command`

### Hint 1

Collect the words into a `Vec<&str>` and look at it as a slice. In the text, `parse_price` tells its cases apart by the
number of parts.

### Hint 2

A pattern may hold fixed words and names: `["cancel", word]`. `[first, rest @ ..]` is "one, and any number after it".

### Hint 3

The order of the arms does the checking of the count: first the right shapes, then "one of the three words, with anything
after it", and last everything else.

### Hint 4

`Seat::parse` returns an `Option`. `ok_or_else` turns it into a `Result` with your error, and `collect` or `?` stops at
the first bad one.
