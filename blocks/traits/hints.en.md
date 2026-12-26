# Hints: traits and types

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `largest`

### Hint 1

Keep the best value seen so far. What should that be before you have looked at anything, and what if there is
nothing to look at?

### Hint 2

`f64` is `PartialOrd` but not `Ord`, so `Iterator::max` does not work for every `T` here. A `for` loop with `>`
does.

### Hint 3

Deal with the empty slice first: a slice has a method that splits off its first item and returns `None` when there
is none. The bound `Copy` lets you take values out of the slice.

## Exercise 2: `total_area`

### Hint 1

Each element is a different type behind a box. What do they all promise to do?

### Hint 2

You can call a trait method on a `Box<dyn Figure>` just as on the figure itself.

### Hint 3

Turn every figure into its area and add the numbers up. An iterator adapter and `sum` do it; `sum` needs to know
which number type you want.

## Exercise 3: `add` for `Vector`

### Hint 1

`Output` says what type the result has. What do the two parts of the new vector come from?

### Hint 2

You return a new `Vector`; neither `self` nor `other` has to change. Write it as a struct literal.

## Exercise 4: `Display` for `Money`

### Hint 1

The number is in kopiykas. Which two numbers do you need to print, and which two arithmetic operations give them
from one integer?

### Hint 2

Write into the formatter with `write!` and end the function with its result.

### Hint 3

7 kopiykas must appear with a zero in front. The block shows a format specifier that pads with zeros, in the
`Display` example for a time of day.

## Exercise 5: `cmp` for `Task`

### Hint 1

The two fields go in opposite directions. Which one decides first, and when does the second one matter?

### Hint 2

`sort` puts the smallest first. So a task with a higher priority has to count as **smaller**. Numbers and strings
already have `cmp`.

### Hint 3

`Ordering` has methods for both needs: one turns a result around, one says what to compare when the first
comparison says "equal".

## Exercise 6: `most_common`

### Hint 1

First count, then choose. Which collection maps an item to a number?

### Hint 2

The `entry` method adds one to a count and starts it at zero when the item is new. The bounds `Hash + Eq` are what
the map needs; `Clone` is for the value you return.

### Hint 3

A `HashMap` has no order, so walk over the **slice** again to choose. Replace your best item only when a count is
strictly larger. Note that `max_by_key` returns the last of several equal maxima, not the first.
