# Hints: traits and types

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `cube`

### Hint 1

The function has no `self`: there is no parcel yet, you make one. What does it return?

### Hint 2

`Self` stands for `Parcel` here. Write a struct literal with all four fields.

## Exercise 2: `wrap`

### Hint 1

How many faces does the paper cover along the width of the box: one or two?

### Hint 2

`&mut self` lets you change the fields in place with `+=`. Nothing is returned.

## Exercise 3: `Display` for `Parcel`

### Hint 1

Whole kilograms and the grams left over: which two operations on one integer give them?

### Hint 2

7 grams are `0.007`. The text pads cents to two digits with `{:02}`; what changes for three?

### Hint 3

The last expression of `fmt` is the result of `write!`, without a semicolon.

## Exercise 4: `offer`

### Hint 1

You are inside the trait, so you do not know which carrier it is. What does every carrier promise to be able to do?

### Hint 2

Ask `self` for the price, then `match` on the `Option`. Both texts begin with the name.

## Exercise 5: `price` of `Bike`

### Hint 1

Which case has no price at all? Deal with it first and return.

### Hint 2

1000 grams are one kilogram, not two, so "divide and add one" is wrong. Section 5 of the text shows a method that
divides and rounds up.

## Exercise 6: `cheapest`

### Hint 1

`show_cost` in the text looks for the smallest total. What is different here? Some carriers have no price.

### Hint 2

A carrier that refuses must not end the search: go on to the next one. `continue` does that.

### Hint 3

Keep the best price together with the name. Compare so that an equal price does **not** replace the one found earlier.

## Exercise 7: `largest`

### Hint 1

What is the largest value of an empty list? The type of the result has a place for that answer.

### Hint 2

`values.first()` gives an `Option` with the first item. `?` works on it too, because the function returns an `Option`.

### Hint 3

`T: Copy` lets you take a value out from behind a reference with `*`. `T: PartialOrd` lets you use `>`. These are all
the bounds allow, and all you need.
