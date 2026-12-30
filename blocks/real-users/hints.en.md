# Hints: before the first real users

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `ApiKey`, `fmt`

### Hint 1

What may a reader of the log learn from the printed key? Nothing but that a key is there.

### Hint 2

The formatter `f` can write a fixed text. You do not need `self` at all.

## Exercise 2: `choose_id`

### Hint 1

Three conditions make an incoming id acceptable. Name them before you write them.

### Hint 2

Check every byte: `char` and `u8` have methods that tell an ASCII letter or digit. Do not use `is_alphanumeric`, which
accepts letters of all alphabets.

## Exercise 3: `track`

### Hint 1

`next.run(request)` takes the request. Read the header before it.

### Hint 2

The status exists only after the handler has run, and so does the answer whose headers you change.

### Hint 3

`headers_mut()` of the answer takes `insert`; a `String` becomes a header value with `parse`.

## Exercise 4: `page_limit`

### Hint 1

Two bounds and a default. Which number comes first?

### Hint 2

Integers have a method that keeps a value between two others.

## Exercise 5: `page_after`

### Hint 1

The cursor is an id, not a position. Which readings have a larger one?

### Hint 2

How do you learn whether anything follows the page? Look for one more reading than you return.

## Exercise 6: `backoff`

### Hint 1

Order matters: double, then cap, then take the fraction.

### Hint 2

Large numbers overflow. Both `u32` and `Duration` have `saturating_` methods. `Duration` can be multiplied by an `f64`.

## Exercise 7: `call_with_retry`

### Hint 1

`tokio::time::timeout` turns a slow call into an error. Its result has two layers.

### Hint 2

After a failure, decide first whether to stop: what are the two reasons? Sleep only when you do not stop.

### Hint 3

Count attempts from 0, as `backoff` does.

## Exercise 8: `record`

### Hint 1

The lock guard lives until the end of its scope. Keep one guard for looking and storing.

### Hint 2

A known key has two cases: the same reading and a different one.
