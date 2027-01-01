# Self-check: concurrency and async

Answer in your own words before you open an answer.

## Why may a thread of `thread::scope` borrow `meters`, and one of `thread::spawn` may not?

### Answer

The scope waits for its threads, so `meters` is certainly still there. A thread from `thread::spawn` may go on when the function
is long finished, and its borrowed value would be gone.

## A program sends all its messages through a channel and then hangs in `for answer in receiver`. What do you look for?

### Answer

A sender that nobody has dropped. Often it is the first one, from which the clones were made.

## You call `ask_async(&meter);` without `.await`. What happens?

### Answer

Nothing is asked. You have made a future and thrown it away. The compiler warns about it.

## When do you take threads, and when tasks?

### Answer

Tasks for a lot of waiting: network, databases, timers. Threads, or `spawn_blocking`, for a lot of computing, because a
computation gives its thread to nobody.

## A task has the limit `timeout(limit, work)`. Inside, `work` computes for ten seconds without any `.await`. What does the limit do?

### Answer

Nothing in those ten seconds. A future can only be stopped where it pauses, at an `.await`.

## Why does `watch` wait for the stop signal in the pause and not during a round?

### Answer

`select!` drops the futures that lose. A round could stop half done, with some meters asked and others not. In the pause nothing
can be lost.

## What does the compiler catch, and what not: a data race, a deadlock, a blocked task?

### Answer

Only the data race. Against a deadlock helps the same order of locks everywhere, against a blocked task the rule "nothing that
blocks in a task".
