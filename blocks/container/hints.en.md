# Hints: your service in a container

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `finished_stage`

### Hint 1

Which method finds a text from the right end? What must stand before `FROM` so that it begins a line?

### Hint 2

The very first line has no line break before it. So that case needs a look of its own.

## Exercise 2: `is_pinned`

### Hint 1

Cut the line into words. Which of them is the image, whatever stands around it?

### Hint 2

Three things to check on that one word: the marker, the number of digits, and that they really are digits. `char` knows the hexadecimal ones.

## Exercise 3: `runs_as_root`

### Hint 1

You have already written the function that finds the right part of the file. Then the last `USER` in it counts.

### Hint 2

What is the answer when there is no `USER` at all? And what do you do with `:0` before you compare?

## Exercise 4: `gets_sigterm`

### Hint 1

First the simple refusals: no `ENTRYPOINT`, or one that is not a list.

### Hint 2

The program is the first text in quotes. Compare only what stands after its last `/`.

## Exercise 5: `secrets`

### Hint 1

A line can begin in two ways. After that both look alike: a name, and perhaps `=` with a value.

### Hint 2

`KEYBOARD` contains `KEY` and is harmless. So compare whole parts of the name, not pieces.

## Exercise 6: `health_exit_code`

### Hint 1

The status is the second word. Everything on the way to it can be missing: the answer, the word, the number.

### Hint 2

Chain the steps so that every gap becomes `None`. Then only one range leads to 0.
