# Hints: basics

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `parse_finish`

### Hint 1

Which function of step 3 is this like? Start with the same parts of the line.

### Hint 2

A line is good only when there are exactly two parts. The second is `dnf` or a number; which do you check first?

### Hint 3

`parts[1] == "dnf"` compares text. Otherwise try `parse::<u32>()`: `Ok` gives `Outcome::Time`, `Err` means `None` for
the whole line.

## Exercise 2: `describe`

### Hint 1

Which construction goes through the variants of an `enum` and takes the data out of a variant?

### Hint 2

`match finish.outcome` with two arms, each with a `format!`.

## Exercise 3: `fastest`

### Hint 1

The function `highest` of the block is almost what you need. The differences: here the smaller time wins, and not
everybody has a time.

### Hint 2

Keep the best pair "name, seconds" in a variable, `None` at first. Skip those with `DidNotFinish`.

### Hint 3

So that the one listed first wins a tie, replace the best only when the time is **strictly** smaller.

## Exercise 4: `average_time`

### Hint 1

An average is a sum divided by a count. What do you have to count here, both times?

### Hint 2

Two `let mut` variables: the sum and the count. What do you return when the count is 0?

### Hint 3

Division of whole numbers in Rust drops the fraction by itself.

## Exercise 5: `gaps`

### Hint 1

Which method of a slice, used in step 2, gives neighbours in pairs?

### Hint 2

Make an empty `Vec::new()` and `push` the difference of each pair. With fewer than two times there are no pairs.
