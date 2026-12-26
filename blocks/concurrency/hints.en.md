# Hints: concurrency and async

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `parallel_sum`

### Hint 1

Cut the slice into pieces, give each piece to a thread, add the partial sums. All threads need `cost`: they can share a
reference to it, made before the scope.

### Hint 2

Scoped threads may borrow the slice. Slices have a method that yields consecutive pieces of a given length.

### Hint 3

The length of a piece must not be zero, even when the slice is empty, and there must be no more than `parts`
pieces. Which way should the division be rounded?

## Exercise 2: `parallel_map`

### Hint 1

Results arrive in any order. What has to travel with each result so that you can put it in its place?

### Hint 2

Give each worker its own piece of the input and a clone of the sender. Make a result vector of the right length
before you receive.

### Hint 3

The loop over the receiver ends only when every sender is gone, the original one too.

## Exercise 3: `hit`

### Hint 1

One lock covers both the update and the reading of the new count. Why must they not be two locks?

### Hint 2

The `entry` method of the map creates a missing count. It needs an owned key.

## Exercise 4: `total`

### Hint 1

Lock once and look at all the values.

### Hint 2

A map can iterate over its values alone, and an iterator of numbers can be summed.

## Exercise 5: `run_jobs`

### Hint 1

Awaiting one job after another takes the sum of the delays. What lets all of them sleep at once and tells you which
one finished first?

### Hint 2

The block describes `JoinSet`. A spawned task must own what it uses.

### Hint 3

Spawn all jobs first, and only then start to receive results.

## Exercise 6: `within`

### Hint 1

tokio already has a function for a deadline, named in the block.

### Hint 2

It returns a `Result`. You need an `Option`.

## Exercise 7: `collect_until`

### Hint 1

At each step two things can happen first: a message arrives, or somebody cancels.

### Hint 2

Put a `select!` inside a loop, with one branch for `recv` and one for the cancelled future of the token.

### Hint 3

A closed channel is visible in what `recv` returns. Both ways out of the loop return the messages you have.
