# Hints: capstone project

These hints are for the six exercises of the starter; your own project has none. Try first. Open one hint, go back
to the code, and open the next one only when you are stuck again.

## Exercise 1: `add`

### Hint 1

Three steps: clean the title, refuse it when nothing is left, choose the id.

### Hint 2

The id comes from the largest id in the list, not from the length of the list. Why would the length be wrong after
a task is removed?

### Hint 3

The largest value of an iterator is an `Option`: an empty list has none. Which number gives the first id 1?

## Exercise 2: `complete`

### Hint 1

Find the task, then change it. What if there is no such task?

### Hint 2

You need a mutable reference to the element: iterate with `iter_mut`.

## Exercise 3: `open`

### Hint 1

The result holds references, so nothing is copied.

### Hint 2

Keep some of the elements of an iterator and collect them.

## Exercise 4: `to_json`

### Hint 1

`Tracker` already derives what the serializer needs.

### Hint 2

`serde_json` has one function that returns a `String`; its error type is the one in your signature.

## Exercise 5: `from_json`

### Hint 1

This is the opposite direction of exercise 4, with the matching function of the same crate.

### Hint 2

The compiler knows which type to build from the return type of the method.

## Exercise 6: `remove`

### Hint 1

First find the place in the list where the task with this id stands.

### Hint 2

`iter().position(..)` gives that place, and `Vec::remove` takes the element at a place and keeps the order of the
others. When there is no such task, return the error.
