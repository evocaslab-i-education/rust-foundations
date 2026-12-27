# Hints: errors, deeper

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `parse_port`

### Hint 1

Three ways to fail, three variants. Which check must come before you try to read a number?

### Hint 2

`trim()` first. The error of `parse` is not yours: `map_err(PortError::NotANumber)` changes it.

### Hint 3

`match` on the number lets one arm catch `0`.

## Exercise 2: `source`

### Hint 1

Only one variant holds another error.

### Hint 2

`match self`, and give `Some(cause)` for that variant, `None` for the rest.

### Hint 3

A `&ParseIntError` becomes a `&dyn Error` by itself when the return type asks for it.

## Exercise 3: `sum_lines`

### Hint 1

The result needs the line number, so count the lines as you walk them.

### Hint 2

`enumerate()` comes before you skip blank lines, so that they are counted.

### Hint 3

`map_err(|source| LineError { line: index + 1, source })?` builds your error.

## Exercise 4: `error_chain`

### Hint 1

`source()` gives the next link, until there is none.

### Hint 2

`to_string()` gives the message of one link. Collect them and `join(": ")`.

### Hint 3

Either a `while let` loop, or `std::iter::successors`, which builds an iterator from a first item and a rule for the
next one. What are these two here? If the compiler complains about lifetimes, write the closure as `|&link| ...`: then it
works with the error itself and not with a reference to the reference.

## Exercise 5: `parse_config`

### Hint 1

Keep what you have read so far in variables, and decide what is missing only after the loop.

### Hint 2

`split_once('=')` returns an `Option`; `ok_or(...)` makes it a `Result`.

### Hint 3

`parse_port(value)?` converts its error with the `#[from]` of `ConfigError::Port`.

## Exercise 6: `load_config`

### Hint 1

Two steps can fail, and each needs its own context.

### Hint 2

`use anyhow::Context;` adds `with_context` to a `Result`.

### Hint 3

`with_context` takes a closure that returns the message. What should a person learn from each of the two messages? A
path cannot be put into `{}` as it is: look for a method of `Path` that makes it printable.

## Exercise 7: `exit_code`

### Hint 1

The context you added does not hide the error under it from `downcast_ref`.

### Hint 2

Ask first for your `ConfigError`, then for `std::io::Error`.

### Hint 3

`downcast_ref` returns an `Option`. For a file, the type of the error is not enough: which method of `std::io::Error`
says what went wrong?
