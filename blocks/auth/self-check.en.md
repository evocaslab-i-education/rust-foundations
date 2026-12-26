# Self-check: who may do what

Answer in your own words before you open an answer.

## Why does the server keep the digest of a key and not the key?

### Answer

Whoever gets the database, by a break-in or an old backup, cannot get in with a digest: nobody can compute the key from it.

## A key goes through SHA-256, a password through Argon2. Why not the same for both?

### Answer

A random key of 32 bytes cannot be guessed, however fast one tries. A password can, so each try has to be expensive.

## Ada's key is good, but she asks for a parcel that belongs to Alan. Which answer do you choose, and why?

### Answer

404, the same as for a parcel that does not exist. With 403 she would learn that there is such a parcel.

## What does it help that `get_report` takes a `Caller`, and what does it not help against?

### Answer

The handler cannot run without a checked key. But nobody is forced to write the argument: only a test over all routes finds a forgotten one.

## A phone with a key gets lost. What do you do?

### Answer

Take the key back; from the next request on it is worth nothing. If every device has a key of its own, all the others go on working.

## Everything is done as in this block, but the server speaks plain HTTP over the internet. What is the danger?

### Answer

Everybody on the way can read the key or the password in the request and use it. Only HTTPS hides them.
