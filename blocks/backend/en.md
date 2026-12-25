# Backend

> **You need first:** [Concurrency and async](../concurrency/en.md), [Ecosystem](../ecosystem/en.md).

A backend receives requests, checks them, reads or writes data and answers. This block builds a small HTTP API with
[axum](https://docs.rs/axum) and a database with [sqlx](https://docs.rs/sqlx) and SQLite, so nothing needs a
server to be installed. The example is in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p backend             # sends a few requests inside the program
cargo run -p backend -- serve    # listens on http://127.0.0.1:3000
cargo test -p backend
```

## Routes and handlers

A handler is an `async fn`. Its arguments are **extractors** that take data from the request, and its return value
becomes the response.

```rust
let app = Router::new()
    .route("/books", get(list_books).post(create_book))
    .route("/books/{id}", get(get_book))
    .with_state(pool);
```

- `Path<i64>` reads a part of the URL, `Query<T>` the query string, `Json<T>` the body.
- An extractor that reads the body, such as `Json`, must be the **last** argument.
- If an extractor fails, axum answers by itself: 400 for bad JSON syntax or a bad path, 415 for a missing
  JSON content type, 422 for JSON of the wrong shape.
- `State<T>` gives the handler shared things such as a database pool. A pool is cheap to clone.

`axum::serve(listener, app)` runs it on a `tokio::net::TcpListener`.

## A JSON API

Use separate types for input and output: `NewBook` has no `id`, so a client cannot choose one. Answer with a
meaningful status: 200 for data, 201 for something created, 204 for nothing to return, 4xx when the client must
change the request, 5xx when the server failed.

Put `#[serde(deny_unknown_fields)]` on your request types, except one that uses `#[serde(flatten)]`: serde does not
support the two together. By default serde drops a field that it does not know. A client that misspells an optional
field then gets a success answer, and the value is lost without a word. With the attribute the answer is 422, and the
client can fix the name.

Check input **before** you use it. Serde checks the shape; you check the meaning (not empty, not too long, within
range).

## Errors to status codes

Make one error type for the API and implement `IntoResponse` once. Then a handler returns
`Result<_, ApiError>` and uses `?`.

```rust
#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("no such book")]
    NotFound,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}
```

For a 500 answer, log the details on the server and send a short message. A database error text can reveal table
names and queries.

Not every error answer comes from your code. This is the way of `POST /books` in the example:

[Who answers a request, and with which code](pictures.yaml#request)

## Databases with sqlx

```rust
let book = sqlx::query_as("SELECT id, title, author FROM books WHERE id = ?")
    .bind(id)
    .fetch_optional(&pool)
    .await?;
```

- **Always bind values** (`?` in SQLite, `$1` in PostgreSQL). Never build SQL with `format!`: that is SQL
  injection. sqlx accepts only a literal (`&'static str`) unless you say explicitly that you checked the text.
- `fetch_one`, `fetch_optional`, `fetch_all` say how many rows you expect. `#[derive(sqlx::FromRow)]` maps a row to
  a struct.
- The `query!` macros check SQL against a real database schema at compile time; they need `DATABASE_URL` or saved
  query data at build time. This block uses the functions, which check at run time.
- Changes that belong together go in a transaction: `let mut tx = pool.begin().await?;` then `tx.commit().await?`.
  If `tx` is dropped without a commit, the changes are rolled back.

SQLite in memory (`sqlite::memory:`) suits tests. The data is gone when the last connection closes, so this code
keeps a single connection and never lets the pool close it.

## Migrations

The schema lives in numbered files, such as `migrations/0001_books.sql`. `sqlx::migrate!("./migrations")` embeds
them in the program and `run(&pool)` applies the new ones, recording which were applied. Never edit a migration
that already ran somewhere: add a new one. sqlx compares checksums and refuses a changed file. A small `build.rs`
tells Cargo to rebuild when the folder changes.

> A bank transfer has two steps: take money from account A and add it to account B. Doing both in one transaction
> means that if anything fails halfway, neither change sticks and everything rolls back. Database migrations are like
> numbered pages in a bound ledger: you never erase page 1 after it has been signed — you add page 2. Where the
> picture breaks: in a paper ledger someone can still alter an old page or forget to cross out a half-finished
> transfer, while `sqlx` checks migration checksums automatically and rolls back any transaction dropped without
> commit.

## Testing handlers without a port

A `Router` is a `tower::Service`: a function from request to response. Tests call it directly.

```rust
let response = app.clone().oneshot(Request::get("/books").body(Body::empty())?).await?;
assert_eq!(response.status(), StatusCode::OK);
```

`ServiceExt::oneshot` comes from `tower`, `axum::body::to_bytes` reads the body. Such tests are fast, need no free
port and can run in parallel, each with its own database.

## gRPC in short

gRPC is a way to call functions of another service. You describe messages and services in a `.proto` file
(Protocol Buffers), and a tool generates Rust types and traits from it. It runs over HTTP/2, sends compact binary
messages and supports streams from the client, from the server or both. In Rust the usual library is
[tonic](https://docs.rs/tonic) with `prost`; generating code needs the `protoc` compiler. It suits calls between
your own services with a strict contract. For public APIs and browsers, JSON over HTTP is usually simpler (a
browser needs the gRPC-Web variant).

## Exercises

Solve the six exercises in [`code/src/lib.rs`](code/src/lib.rs): map errors to status codes, check a note, write
and read the database, and write the two handlers. The tests call the router without a network. Then run:

```bash
cargo test -p backend -- --ignored
```
