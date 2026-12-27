# Hints: a service for real users

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `Config::from_lookup`

### Hint 1

Each variable has three cases: absent, good, bad. Only "absent" uses the default.

### Hint 2

Match on what `lookup` returns. A value is bad when it does not parse **or** is outside the allowed range.

### Hint 3

Parsing into an unsigned type already refuses a minus sign. Read the queue size first, and return at once on the
first bad variable with its full name.

## Exercise 2: `clean_topic`

### Hint 1

The order of the three checks is given. What do you check them on: the original text or the trimmed one?

### Hint 2

Count characters, not bytes. `char` has a method that tells whether it is a control character.

## Exercise 3: `issue`

### Hint 1

Decide first whether there is room. When there is none, nothing may change, the number included.

### Hint 2

`last_number` remembers what was given out, even when the queue is empty again.

## Exercise 4: `health_status`

### Hint 1

For one of the two checks the answer never depends on `health`. Which one, and why would anything else do harm?

### Hint 2

Ask of each field: should somebody send a new request here while this is so? One reason against it is enough.

## Exercise 5: `record`

### Hint 1

The method takes `&self`, yet it changes counters. That is what the atomic types are for. Reading a counter and then
writing it back are two steps: what may another thread do between them?

### Hint 2

`fetch_add` adds to an atomic. These counters publish no other data, so the weakest ordering is enough.

### Hint 3

A range of status codes can tell whether it contains a number. Both ends belong to the server errors.

## Exercise 6: `render`

### Hint 1

Read both counters, then build one string.

### Hint 2

The test compares the whole text, so check the line break after the second line.

## Exercise 7: `drain`

### Hint 1

Two parts: wait for all tasks, and put a deadline on the waiting. What happens to the rest when time runs out?

### Hint 2

`join_next` returns `None` when no task is left. Wrap a loop over it in `tokio::time::timeout`, and keep the set
outside, so that you still have it afterwards. You will need `mut` in the signature.

### Hint 3

Asking tasks to abort is not the same as waiting until they are gone. `JoinSet` has one method that does both.
