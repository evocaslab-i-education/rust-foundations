# Hints: ownership and memory

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `append_total`

### Hint 1

The function owns `values`: nobody else sees it any more. What do you need to write in the signature to change it?

### Hint 2

Two steps: the sum of the values that are in the list now, then one new element at its end. In which order, and why?

### Hint 3

A parameter can be `mut values: Vec<i64>`. The sum of an empty iterator is 0, so the empty list needs no special case.

## Exercise 2: `longer`

### Hint 1

`len()` counts bytes. Which method of `&str` walks over the characters?

### Hint 2

Decide what happens when both counts are equal, and choose between `>` and `>=` for that case.

## Exercise 3: `trim_zeros`

### Hint 1

The result is a part of the input, so you only need two positions: where it starts and where it ends.

### Hint 2

Look for the first and the last element that is not zero. `iter().position(..)` and `iter().rposition(..)` give
positions.

### Hint 3

When there is no such element, the answer is an empty slice. Remember that the end of a range is not included.

## Exercise 4: `squeeze_spaces`

### Hint 1

Answer one question first: does the text have two spaces in a row anywhere? If not, there is nothing to allocate.

### Hint 2

For the other case build a new `String` character by character and remember whether the previous one was a space.

### Hint 3

Only spaces count here: `split_whitespace` would also remove tabs and the spaces at the ends.

## Exercise 5: `Percent::try_from`

### Hint 1

`value as u8` turns 256 into 0. Which conversion returns a `Result` instead?

### Hint 2

Two things can be wrong: the number does not fit in `u8`, or it fits and is above 100. Both give the same error, with
the original number in it.

## Exercise 6: `Log::record`

### Hint 1

`self` is a shared reference, but `lines` is a `RefCell`. Which of its methods gives access for writing?

### Hint 2

The vector stores `String`, and you have a `&str`: make an owned text. Let the borrow end with the statement.

## Exercise 7: `Chain::sum`

### Hint 1

`match` on `self` and write down the answer for `End`. What does the sum of a link consist of?

### Hint 2

The rest of the chain is a `Chain` too, inside a box, and it has the same method.
