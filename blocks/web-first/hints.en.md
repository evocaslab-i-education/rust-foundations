# Hints: a first web service

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again.

## Exercise 1: `add_points`

### Hint 1

Check everything that can fail **before** you change the board. In which order does the task want the checks?

### Hint 2

`trim()` removes the spaces around a text. To change a score that is already there, walk over
`board.iter_mut()`: it lends each element so that you can change it.

### Hint 3

Inside the loop, `score.points += points;` changes the score, and `return Ok(score.points);` leaves the function. After
the loop the team is new: `push` it.

## Exercise 2: `refusal`

### Hint 1

The result is a tuple of two values. `match` on the error.

### Hint 2

The codes are constants of `StatusCode`; you saw one of the two in the block, and the other is the one for a bad
request.

### Hint 3

`TooMany(number)` gives you the number for `format!`; `*number` is its value behind the reference.

## Exercise 3: `list_scores`

### Hint 1

Look at `get_report` in the block. What is different here?

### Hint 2

`lock().await` gives you the board for your turn. The answer must own its data, because the turn ends when the function
returns.

### Hint 3

What you hold after the lock only gives access to the list. Which method from the ownership block makes a value of
your own? The return type tells you what to wrap it in.

## Exercise 4: `post_points`

### Hint 1

You have `add_points` and `refusal`. Which of them does the work, and which explains a failure?

### Hint 2

Lock the board with `let mut board = board.lock().await;`. A closure can call `refusal` for `map_err`:
`.map_err(|error| refusal(&error))?`.

### Hint 3

Build the `Score` for the answer from the trimmed name and the total that `add_points` returned.

## Exercise 5: `get_leader`

### Hint 1

Lock the board as in exercise 3 and find one team. Think about the answer for an empty board.

### Hint 2

Walk over `board.iter()` and keep the best team so far in an `Option`. Replace it only for **strictly** more points:
then the first one stays on a tie.

### Hint 3

Finish with a `match`: for `Some` return a copy of the team in `Json`, for `None` the status 404 and the text from
the task.
