# Self-check: before the first real users

Answer in your own words before you open an answer.

## A colleague prints the last four characters of a token "to see which one is used". What do you say?

### Answer

They are part of the secret and stay in the log for a long time. Give the token a name that is not secret, or log
which setting it came from.

## Why send the request id back to the client and not only write it in the log?

### Answer

The person who reports the fault can quote it. One search then finds all lines of exactly that request.

## A list uses "skip 20, take 20". What goes wrong while the user reads page one?

### Answer

An item added or deleted before the position shifts the rest: page two repeats an item or skips one. A cursor after
the last seen id does not shift.

## The answer to "store this reading" never arrives. May the client send it again?

### Answer

Only with an idempotency key, the same as the first time. The client cannot know whether the reading was stored.

## Why is the random part of the wait needed?

### Answer

Clients that failed together would retry together. The random part spreads them out, so the server can recover.

## When is a unique constraint in the database better than an idempotency key?

### Answer

When the data itself must not repeat, such as one booking per seat or one account per email. A unique constraint needs
no extra key table or expiry window and stops duplicates even with a different key or after old keys are forgotten. Keep
an idempotency key when identical data can validly mean two separate actions, so only the client knows whether a request
is a retry.
