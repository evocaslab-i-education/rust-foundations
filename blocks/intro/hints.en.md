# Hints: intro

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `change`

### Hint 1

When is "there is no change to give" an ordinary answer and not a mistake? Look at the type of the result.

### Hint 2

You have already written a function that subtracts and does not panic. This is the same case. Mind which number is
taken away from which.

## Exercise 2: `change_message`

### Hint 1

Two texts, two attempts to read a number. Which construction of step 3 looks at both results together?

### Hint 2

In the arm where both numbers exist you need one more `match`: on the result of the function of exercise 1.

### Hint 3

`format!("change {value}")` builds a text with a value in it: the same writing as `println!`, but the result is not
printed, it is returned as a `String`. The method `.to_string()` turns a fixed text into a `String`.

## Exercise 3: `minutes_between`

### Hint 1

Two times of a day are easier to compare when each is a single number. Which one?

### Hint 2

Minutes since midnight: hours × 60 + minutes. Check the limits first (`hour < 24`, `minute < 60`) and return `None`
when something is wrong. `||` ("or") joins conditions.

### Hint 3

After the checks what is left is the same subtraction that can return `None`.

## Exercise 4: `buy_two`

### Hint 1

The two purchases happen one after the other: pay the first price, then pay the second from what is left.

### Hint 2

Adding the prices is risky: the sum may not fit in a `u32`. `checked_sub` subtracts and tells you whether it worked.

### Hint 3

`match` on the first `checked_sub`: with nothing left the answer is `None`; otherwise subtract the second price from
the rest in the same way.
