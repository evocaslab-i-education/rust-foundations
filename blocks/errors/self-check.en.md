# Self-check: error handling

Answer in your own words before you open an answer.

## Why does `parse_line` return `Result` and not `Option` now?

### Answer

`None` only says that there is no value. `Err` carries a reason, so the caller can tell the person what is wrong.

## What does `?` do when the value is `Err`, and what must be true of the function around it?

### Answer

It returns that error from the function at once. The function must return a `Result` with an error type that the error
is, or can be converted into; otherwise the compiler answers E0277.

## What would happen if `parse_text` skipped a bad line, and you then added a reading?

### Answer

The program would save the list without the skipped line: it would be gone from the file for good. That is why loading
fails instead.

## Why does a missing file give exit code 1 and a damaged line 2?

### Answer

The code tells a script who has to act: 2 means that what the program was given is wrong and a person must fix it, 1
means that the system failed. A mistyped file name is arguably the person's mistake too; the program cannot tell it
from other reasons why a read fails.

## When is a panic right?

### Answer

For a bug, something that cannot happen. A missing file or bad input can happen, so it is a `Result`.

## You add a variant `AppError::Empty` for a file with no readings. What will the compiler make you change?

### Answer

`describe` and `exit_code` both list every variant and have no `_` arm, so each is refused (E0004) until the new
variant has an arm: you cannot forget its message or its exit code.
