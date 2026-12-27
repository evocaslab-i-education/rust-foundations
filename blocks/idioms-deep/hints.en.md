# Hints: idioms, deeper

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `add_line`

### Hint 1

The method takes `self` by value, so the draft is yours. What has to change before you give it back?

### Hint 2

You may write `mut self` in the signature. The parameter is `impl Into<String>`: which method turns it into the
type that `lines` holds?

## Exercise 2: `publish`

### Hint 1

`Post<Draft>` and `Post<Published>` are two different types. Can you return `self`?

### Hint 2

Build a new `Post` with a struct literal. The lines move over; the other field has no data at all.

### Hint 3

The value of a `PhantomData` field is written the same way as in `new`. The compiler works out the state from the
return type.

## Exercise 3: `build`

### Hint 1

Two rules: one about the address, one about the retries that nobody set.

### Hint 2

`Option` has a method that returns the value inside or a default that you give.

### Hint 3

Check the address first and return early. Then move the fields of `self` into a `Request`; nothing needs a clone.

## Exercise 4: `flush`

### Hint 1

You have `&mut self`, so you cannot move `lines` out and leave a hole. What can you leave behind instead?

### Hint 2

Look at the section on `mem::take` in the block.

### Hint 3

Decide whether to count the flush **before** you take the lines, or look at what you took.

## Exercise 5: `advance`

### Hint 1

The new state is built from the data of the old one. To own that data you first have to get the whole old value out
of `*self`.

### Hint 2

`mem::replace` puts a simple state into `self` and gives you the old one. Then `match` on the old value by value.

### Hint 3

A queued job and a running job do the same thing with their list of steps: take the first one, keep the others in
order. One small helper can serve both. Removing the first item of an empty `Vec` panics, so ask before you remove.

## Exercise 6: `shout_all`

### Hint 1

The argument is anything that can become an iterator, and each item can be read as `&str`. Which two methods give
you those?

### Hint 2

Build one new `String` per word and collect them.

### Hint 3

`str` has a method for capital letters that also works for Cyrillic; its variant with `ascii` in the name does not.
