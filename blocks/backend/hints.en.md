# Hints: backend

Try first. Open one hint, go back to the code, and open the next one only when you are stuck again. The tests of an
exercise are its exact rules: read them.

## Exercise 1: `status`

### Hint 1

One status code per variant. Which construct makes the compiler check that no variant is forgotten?

### Hint 2

`StatusCode` has a named constant for each code. Look up the names for 422 and 500.

## Exercise 2: `clean_text`

### Hint 1

Trim first, then measure what is left.

### Hint 2

`len` of a string counts bytes. The limit is in characters.

## Exercise 3: `insert_note`

### Hint 1

The database chooses the id. How do you get it back together with the text?

### Hint 2

SQLite can return the inserted row from the `INSERT` itself, with a `RETURNING` clause. `query_as` maps that row to
`Note`.

### Hint 3

The text goes in with `bind`, never into the SQL string. You expect exactly one row.

## Exercise 4: `find_note`

### Hint 1

The block shows a query of the same shape for another table.

### Hint 2

Which `fetch_` method fits "one row or none"?

## Exercise 5: `create_note`

### Hint 1

You already wrote both steps as functions. The handler only joins them and picks the status.

### Hint 2

`?` turns a `sqlx::Error` into an `ApiError` thanks to `#[from]`. `clean_text` returns the error type directly.

### Hint 3

The success value is a pair: the status and the note wrapped in `Json`.

## Exercise 6: `get_note`

### Hint 1

`find_note` returns an `Option` inside a `Result`. What does each of the three cases become?

### Hint 2

`Option` has a method that turns `None` into an error that you choose; then `?` does the rest.

## Exercise 7: `import_notes`

### Hint 1

You cannot use `insert_note` here: it takes the pool, and each of its queries would stay on its own. What makes several
queries one?

### Hint 2

Inside a transaction a query is executed on `&mut *tx` and not on the pool.

### Hint 3

`?` in the middle of the loop leaves the function, and `tx` is dropped. What happens to the rows then? And which line makes
them stay when all is well?
