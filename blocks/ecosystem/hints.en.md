# Hints: ecosystem

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `word_counts`

### Hint 1

Three steps: cut the text into words, make each word comparable, count.

### Hint 2

`split` with a closure that rejects letters and digits gives the words, and also empty pieces that you must drop.

### Hint 3

The `entry` method of the map does the counting. It works for `BTreeMap` as for `HashMap`.

## Exercise 2: `parse_duration`

### Hint 1

Read character by character. A digit adds to the current number; a unit letter finishes it.

### Hint 2

You need to know whether any digit came before a unit, and whether digits are left over at the end. An `Option`
for the current number answers both.

### Hint 3

Use checked multiplication and addition everywhere, also while you build the number, and turn `None` into
`TooLarge`.

## Exercise 3: `open_titles`

### Hint 1

`Todo` already knows how to be read from JSON. What type does the whole document have?

### Hint 2

`serde_json::from_str` returns the type you ask for, and `?` passes its error on.

### Hint 3

Keep the tasks that are not done and move their titles into the result.

## Exercise 4: `add_days`

### Hint 1

Parse the date, move it, turn it back into text. The block has a short example of this library.

### Hint 2

The number of days may be far too large. Which way of making a span returns an error instead of panicking?

### Hint 3

Adding the span can fail too, so it is the checked method that you need. A date prints itself in the wanted form.

## Exercise 5: `load_config`

### Hint 1

Read the file into a struct of its own where each key may be missing. Then apply the layers one after another.

### Hint 2

`Option` fields express "may be missing". One serde attribute makes unknown keys an error. `toml::from_str` does the
reading, and an empty text is valid TOML.

### Hint 3

A port in the file that is too large is already refused by the type of the field. For the override, parse it
yourself and keep the original text in the error: `map_err` does that.

## Exercise 6: `payment_days`

### Hint 1

Make a span of months, not of days. What does the library do when the new month is too short?

### Hint 2

Going on from the last result loses the day: from 31 January you get to 28 February and never back to 31. From which date
should every step begin?

### Hint 3

The numbers from 0 up to `count`, each turned into one `Result`. One `collect` makes a single `Result` of them.

## Exercise 7: `pick_winners`

### Hint 1

The exercise names the trait to look at. Which of its methods takes several **different** elements?

### Hint 2

Its documentation says what happens when you ask for more than there is. Check it before you write your own limit.

### Hint 3

The method gives references; the result has to own its strings. Pass `rng` on and do not create another generator.
