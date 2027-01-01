# Hints: iterators and closures

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `debtors`

### Hint 1

Two steps: first choose the orders, then take one field of each. In step 1 of the text one method does both; here
`filter` and `map` one after the other read more easily.

### Hint 2

`filter` keeps a value when its closure returns `true`. The order must **not** be paid.

### Hint 3

The result holds `&str`, and the field is a `String`. `uses` in the text does the same with the day.

## Exercise 2: `income`

### Hint 1

Choose, turn into numbers, add up.

### Hint 2

The function's result already says which number type `sum` has to make, so nothing more is needed when `sum()` is the
last expression.

## Exercise 3: `parse_amounts`

### Hint 1

Do it for one word first: what does `parse` give, and what must the error be instead?

### Hint 2

Remove the spaces **before** you parse; then the word in the error has none either.

### Hint 3

If each step gives a `Result<u32, String>`, then `collect` makes the `Result<Vec<u32>, String>` by itself. `parse_text`
in the text works like that.

## Exercise 4: `add_fee`

### Hint 1

The table in section 4 has three ways to walk through a list. Which one lets you change the orders in place?

### Hint 2

A `for` with an `if` inside is fine here. Nothing is collected: the list that you were given changes.

## Exercise 5: `by_customer`

### Hint 1

`by_month` in the text has the same shape. What is the key here, and what is added?

### Hint 2

The keys of the result are `&str` borrowed from the orders, not new `String`s.

## Exercise 6: `most_common`

### Hint 1

Count first, then choose. The bounds `Hash + Eq` are what a `HashMap` needs of its keys.

### Hint 2

A `HashMap` has no order, so walk over the **list** again to choose: then you meet the first one first.

### Hint 3

Replace your best item only when a count is strictly larger. `max_by_key` would keep the last of several equal ones.
`Clone` is for the value you return.

## Exercise 7: `next`

### Hint 1

`left` is the number that comes out next. What does it mean when it is 0?

### Hint 2

You have to return the number from **before** the change. Keep it in a variable, then make `left` smaller.
