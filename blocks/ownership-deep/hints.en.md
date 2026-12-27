# Hints: ownership, deeper

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `longer`

### Hint 1

`len()` counts bytes. Which method of `&str` walks over the characters?

### Hint 2

Decide what happens when both counts are equal, and choose between `>` and `>=` for that case.

## Exercise 2: `squeeze_spaces`

### Hint 1

Answer one question first: does the text have two spaces in a row anywhere? If not, there is nothing to allocate.

### Hint 2

For the other case build a new `String` character by character and remember whether the previous one was a space.

### Hint 3

Only spaces count here: `split_whitespace` would also remove tabs and the spaces at the ends.

## Exercise 3: `Percent::try_from`

### Hint 1

`value as u8` turns 256 into 0. Which conversion returns a `Result` instead?

### Hint 2

Two things can be wrong: the number does not fit in `u8`, or it fits and is above 100. Both give the same error, with
the original number in it.

## Exercise 4: `Log::record`

### Hint 1

`self` is a shared reference, but `lines` is a `RefCell`. Which of its methods gives access for writing?

### Hint 2

The vector stores `String`, and you have a `&str`: make an owned text.

### Hint 3

Ask for the last line and write through the same `borrow_mut()`. A second borrow while the first is still held panics.

## Exercise 5: `Chain::sum`

### Hint 1

`match` on `self` and write down the answer for `End`. What does the sum of a link consist of?

### Hint 2

The rest of the chain is a `Chain` too, inside a box, and it has the same method.

## Exercise 6: `next_word`

### Hint 1

`rest` always holds what has not been handed out yet. What has to be removed from its front before a word can begin?

### Hint 2

Find the next space. If there is none, the word goes to the end of the text. `split_at` gives both parts without copying.

### Hint 3

Copy the reference out first: `let text = self.rest;` has the lifetime of the text and not that of `self`.

## Exercise 7: `house`

### Hint 1

`Rc::new` would make a new price. What gives one more owner to the price that is there?

### Hint 2

`map` over the numbers, and inside it make one more owner for each tenant. The closure gets `&u32`, the field wants `u32`.
