# Hints: who may do what

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `fmt` of `PickupCode`

### Hint 1

The block does the same for its token. Which macro writes into `f`?

### Hint 2

The macro returns just the type that `fmt` has to return.

## Exercise 2: `key_in_header`

### Hint 1

Cut the header at the first space. What if there is none?

### Hint 2

Three things must be right: the scheme, whatever its letters, and a key that is neither empty nor has a second space.

## Exercise 3: `code_digest`

### Hint 1

`Sha256::digest` takes bytes and gives bytes. How do you get the bytes of a text?

### Hint 2

Two digits for every byte: what happens to a byte below 16 if you forget the zero in the format?

## Exercise 4: `see`

### Hint 1

Go from the outside in: is there a user, is there such a parcel, may this user see it?

### Hint 2

`ok_or` turns a missing value into the refusal you want, and `?` returns it.

## Exercise 5: `open_locker`

### Hint 1

Most of the rules are written already. Which function knows them?

### Hint 2

Who can see a parcel and still may not open it?

## Exercise 6: `may_try`

### Hint 1

Nobody has tried this locker yet: what does the map give you, and what is the answer?

### Hint 2

There are two reasons to say yes. Exactly `PAUSE` seconds after the last wrong code the pause is over.

## Exercise 7: `note`

### Hint 1

A right code removes the entry. For a wrong one you need the entry or a new one: which method of the map does that?

### Hint 2

If the count is full already, a pause has just ended. From which number does it then go on?
