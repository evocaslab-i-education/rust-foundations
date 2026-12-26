# Hints: tooling

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `may_take`

### Hint 1

There are two conditions: not older, and nothing broken. Tuples compare from left to right, so the first one is short.

### Hint 2

For the second, ask where the first number that is not 0 stands: at the front, in the middle or at the end. A `match` on
the tuple `wanted` can tell these three apart.

## Exercise 2: `features_to_build`

### Hint 1

The library is built once. Collect everything that anybody asks for; a set forgets repetitions by itself.

### Hint 2

Do the defaults stay off when **one** crate says no, or only when **all** of them do?

## Exercise 3: `lock_changes`

### Hint 1

For each name there are four cases: in both and equal, in both and different, only in the old list, only in the new one.

### Hint 2

Two maps make it easy to look a name up. You need the names of **both**, each of them once, in order.

### Hint 3

A `match` on the pair of the two lookups shows all cases next to each other.

## Exercise 4: `smallest_failing`

### Hint 1

With 40 questions you cannot try every number. But each answer can rule out half of those that are left.

### Hint 2

Keep two borders between which the answer lies. If the middle fails, the answer is the middle or below it; if not, it is
above.

### Hint 3

The sum of two large `u32` overflows. Add half of the **distance** to the lower border instead.
