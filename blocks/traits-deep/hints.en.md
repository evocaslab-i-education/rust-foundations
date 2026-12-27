# Hints: traits, deeper

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `add` for `Vector`

### Hint 1

`Output` says what type the result has. Where does each of its two parts come from?

### Hint 2

You return a new `Vector`; neither `self` nor `other` has to change.

## Exercise 2: `mul` for `i32`

### Hint 1

Here `self` is the number on the left of `*`, not the vector.

### Hint 2

`self` is a plain `i32`, so you can multiply it by one part of the vector at a time.

## Exercise 3: `cmp` for `Task`

### Hint 1

The two fields go in opposite directions. Which one decides first, and when does the second one matter?

### Hint 2

`sort` puts the smallest first. So a task with a higher priority has to count as **smaller**. Section 3 says how to
turn a comparison around.

### Hint 3

The titles are compared only when the priorities are equal. One method in section 3 does exactly that.

## Exercise 4: `Display` for `Tags`

### Hint 1

There is one space fewer than there are labels. Which label has no space in front of it?

### Hint 2

You may call `write!` several times. Each call returns a `Result`, so put `?` after it, and end with `Ok(())`.

## Exercise 5: `eq` for `Login`

### Hint 1

`eq_ignore_ascii_case` knows only the Latin letters `a` to `z`. The test has a Ukrainian name.

### Hint 2

A `String` can make its lower case form. Compare the two forms.

## Exercise 6: `hash` for `Login`

### Hint 1

Which text do two equal names have in common? Only that text may go into the hash.

### Hint 2

`String` already has `Hash`: call its `hash` and hand `state` over. The plate in section 3 does the same.
