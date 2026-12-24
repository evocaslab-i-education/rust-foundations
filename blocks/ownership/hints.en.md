# Hints: ownership and memory

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `append_total`

### Hint 1

The function owns `values`: nobody else sees it any more. What do you need to write in the signature to change it?

### Hint 2

Two steps: the sum of the values that are in the list now, then one new element at its end. In which order, and why?

### Hint 3

A parameter can be `mut values: Vec<i64>`. The sum of an empty iterator is 0, so the empty list needs no special case.

## Exercise 2: `trim_zeros`

### Hint 1

The result is a part of the input, so you only need two positions: where it starts and where it ends.

### Hint 2

Count the zeros on each side. A `while` loop repeats its block as long as the condition holds: start with
`start = 0` and increase it while `start < values.len() && values[start] == 0`. Move `end` from the other side.

### Hint 3

The end of a range is not included. Do not let `end` move before `start`: then a list of only zeros also gives an
empty slice.

## Exercise 3: `add_song`

### Hint 1

Ask first whether the title is already there. How do you compare a `String` with a `&str`?

### Hint 2

Walk over `playlist` with a `for` loop and compare each title: `song == title`. What do you return as soon as you
find one?

### Hint 3

To put a `&str` into a list of `String` you need your own copy: `to_string()`.

## Exercise 4: `take_next`

### Hint 1

Why does `queue[0]` not do? Read what the compiler says (E0507).

### Hint 2

You have to **take** the element out of the list, not borrow it. `Vec` has a method that removes the element at a
position and returns it.

### Hint 3

That method panics when the position does not exist, so check for an empty queue first.

## Exercise 5: `longest_title`

### Hint 1

The result `Option<&str>` refers to the input. Do you need to copy anything for that?

### Hint 2

`len()` counts bytes. What counts characters?

### Hint 3

Keep the best title in a variable and replace it only when the new one is **strictly** longer.
