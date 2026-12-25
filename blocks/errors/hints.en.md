# Hints: error handling

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `parse_time`

### Hint 1

Three checks, one per way to fail, in the order of the task. Which of them must come first for the others to make sense?

### Hint 2

`split_once(':')` cuts a text at the first `:` into two parts and returns an `Option`. `ok_or(...)` turns an `Option`
into a `Result`, and then `?` works.

### Hint 3

`parse::<u32>()` fails with its own error type, not yours: change it with `map_err`. The closure needs the part that
did not parse.

## Exercise 2: `parse_times`

### Hint 1

You already have a function for one line. What is missing in its error?

### Hint 2

Walk over `text.lines().enumerate()` and `push` into a `Vec`. Lines are counted from 1.

### Hint 3

A struct can be built inside a closure: `.map_err(|cause| LineError { line: index + 1, cause })?`.

## Exercise 3: `shift_length`

### Hint 1

Both texts are read the same way. How does the caller learn which one was wrong?

### Hint 2

Look at the variants of `ShiftError`: two of them take a `TimeError`, so they can be handed to `map_err` as they are.

### Hint 3

`end - start` on a `u32` cannot go below zero. Use `checked_sub` and say what `None` means here.

## Exercise 4: `explain`

### Hint 1

`match` on the error. Which variants carry a `TimeError` inside?

### Hint 2

Write a second small function that turns a `&TimeError` into its words, and use it twice.

### Hint 3

`format!("start: {}", reason(cause))` builds the line, if your small function is called `reason`.

## Exercise 5: `total_minutes`

### Hint 1

`shift_length` of exercise 3 already counts one shift. What is left is to walk over all of them and add.

### Hint 2

`shifts.iter().enumerate()` gives the position of a shift. It counts from 0, the error counts from 1.

### Hint 3

`map_err` adds the number to the error, and `?` returns it from the function at once.
