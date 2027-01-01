# Self-check: backend

Answer in your own words before you open an answer.

## An import of 1000 readings fails at line 900. What is in the database?

### Answer

What was there before. The transaction never reached `commit`, so all its rows are undone. You can repair the file and simply
start the import again.

## Why does the same reading sent twice get 200, but another value for the same day 409?

### Answer

The repeat asks for something that is already true, so the client can be content. The other value contradicts what is stored.
A person has to look at that, and trying again will not help.

## The rule "never smaller than the last value" is in your code. Why must the check and the `INSERT` be in one transaction?

### Answer

Because another request may write in between. Then your check was right when it was made, and is wrong at the moment of
writing.

## What would happen if a value were put into the SQL text with `format!`?

### Answer

The database could not tell your command from the value. Somebody could send a "day" that contains SQL and read or delete data.
With `bind` a value stays a value, whatever is in it.

## A new colleague adds a column to `0001_readings.sql`. On their computer all is well. What happens on the server?

### Answer

The program refuses to start: the migration has run there already, and its text has changed. A new column needs a new file.

## Why does the client only read "the server failed, see its log"?

### Answer

It cannot do anything with the details, but an attacker can: they name tables, files and queries. You need them, so they are
in the log.
