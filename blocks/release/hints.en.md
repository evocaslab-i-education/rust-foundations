# Hints: release without fear

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `old_release_survives`

### Hint 1

Bring the text to one kind of letters and cut it into words. Which words at the beginning decide?

### Hint 2

A slice of words can be matched against a pattern such as `["DROP", ..]`. `_` stands for any one word, the name of the table for example.

## Exercise 2: `from_a_newer_release`

### Hint 1

"Newer" does not mean "bigger than the last one": look at the third case of the test. What do you ask about each number?

### Hint 2

Keep the numbers that `known` does not contain. The order comes last.

## Exercise 3: `may_go`

### Hint 1

Names that begin with year, month and day sort by themselves. Which end do you start from if the newest ones are to stay?

### Hint 2

Go from the newest to the oldest. The first backup of each month that you meet is the newest of that month. `enumerate` tells you how many you have passed.

## Exercise 4: `judge`

### Hint 1

The order of the questions matters. Which one counts even without a single request?

### Hint 2

Dividing whole numbers throws the rest away, and 2.5 becomes 2. Multiply both sides instead. Does the product still fit into a `u32`?

## Exercise 5: `lost_days`

### Hint 1

Read the same rows from both databases, as tuples of day and value. The number of rows alone tells you nothing.

### Hint 2

A row is fine if exactly the same one stands in the copy. Let the query sort them, and `?` hand on the errors.
