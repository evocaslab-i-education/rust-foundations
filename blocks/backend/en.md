# Backend

> **You need first:** [A first web service](../web-first/en.md), [Idioms and type safety](../idioms/en.md).

Your first server kept the readings in memory and wrote the whole file again each time. That is fine for one user at one
table. Now several clients write at once, the network loses answers, and the power may go out in the middle of a write.
This is what a **database** is for.

**In short:** the database keeps the data and looks after "all or nothing"; your code keeps the rules; one type of error
decides what the client gets to see.

**New here:** a table and SQL, values bound with `?`, migrations, transactions, a request that may safely be sent twice,
`From` for errors.

## 1. Run it

SQLite is a database in a single file. It runs inside your program, so there is nothing to install. The first build takes a
while.

```bash
mkdir -p target
cargo run -p backend -- target/readings.db import blocks/backend/code/data/readings.txt
cargo run -p backend -- target/readings.db import blocks/backend/code/data/readings.txt
```

```text
9 new, 0 already there
0 new, 9 already there
```

The second run did no harm. Now the server:

```bash
cargo run -p backend -- target/readings.db serve
```

In a second terminal:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

You get the report you know, and `(200)`. Stop the server with Ctrl+C, start it again and ask again: the readings are still
there.

## 2. Predict

Three requests to the running server. Which status code does each get?

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":61}'
```

<details>
<summary>The answers</summary>

```text
{"day":"2026-05-31","value":60,"new":false} (201)
{"day":"2026-05-31","value":60,"new":false} (200)
not added: there is already a reading of 2026-05-31 (409)
```

201: stored. 200: it is there already, all is well. 409: for this day the server knows something else.

</details>

The second answer matters more than it seems. A phone sends a reading, the server stores it, and the answer gets lost on the
way. The phone cannot know that and sends again. If the repeat is harmless, the client may simply try until an answer
comes. Such a request is called **idempotent**.

## 3. Build

Go on in your own `meterbook`. The command line stays as it is, and next to it comes a second program, `server`, that uses
the same library. In the folder of the course the library is called `backend::meterbook`; in yours it is `meterbook`.

```bash
cargo add axum@0.8.9 --no-default-features --features http1,json,tokio
cargo add serde@1.0.230 --features derive
cargo add tokio@1.54.2 --no-default-features --features macros,net,rt-multi-thread
cargo add sqlx@0.9.1 --no-default-features --features macros,migrate,runtime-tokio,sqlite
```

In `Cargo.toml`, below `[package]`, add `default-run = "meterbook"`, unless it is there already. Then a plain `cargo run` still means the command line.

### Step 1: the library opens a door

The server needs readings and the rule about what may follow what. In `lib.rs`, make these `pub`: `Kind`, `Reading` with its
three fields, `report` and `load`. The two types also get `#[derive(Debug, Clone, PartialEq)]` (`Kind` is `Copy` as well).

Up to now the rule sat inside `add`, together with the `Vec`. The database has no `Vec`, so take the rule out:

```rust
/// May `reading` follow `last`?
///
/// # Errors
///
/// Returns why not: it is smaller, or not later.
pub fn check_next(last: Option<&Reading>, reading: &Reading) -> Result<(), AppError> {
    match last {
        Some(last) if reading.day <= last.day => Err(AppError::NotLater(last.day.clone())),
        Some(last) if use_between(last, reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => Ok(()),
    }
}

/// Put `reading` at the end of the list, if it may follow the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    check_next(readings.last(), &reading)?;
    readings.push(reading);
    Ok(())
}
```

`cargo test` still passes: nothing has changed for the command line.

### Step 2: a table

A database holds **tables** with fixed columns. You describe the table in **SQL**, the language of databases, in a file
`migrations/0001_readings.sql` next to `src`:

```sql
CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0),
    new_meter BOOLEAN NOT NULL
);
```

`PRIMARY KEY` promises that there is only one row for each day. `CHECK` refuses a negative value. The database keeps such
promises even if your code has a mistake.

This file is a **migration**: a numbered step that brings the tables up to date. The program carries the files inside it, and
the database remembers which ones have been run. So that Cargo notices a new one, put this `build.rs` next to `Cargo.toml`:

```rust
//! `sqlx::migrate!` embeds the migration files at compile time: rebuild when they change.

fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

Now `src/bin/server/store.rs`, the only file that knows SQL. First its errors:

```rust
use std::fmt;

use meterbook::day::Day;
use meterbook::{AppError, Kind, Reading, check_next, describe};
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use sqlx::{FromRow, SqlitePool};

/// Why the store did not do what it was asked.
#[derive(Debug)]
pub enum StoreError {
    /// The rules of the meter say no.
    Refused(AppError),
    /// The database failed.
    Database(sqlx::Error),
    /// A row that this program would never write.
    Damaged(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Refused(error) => write!(f, "{}", describe(error)),
            StoreError::Database(error) => write!(f, "the database failed: {error}"),
            StoreError::Damaged(text) => write!(f, "the database holds `{text}`, not a day"),
        }
    }
}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self {
        StoreError::Database(error)
    }
}

impl From<AppError> for StoreError {
    fn from(error: AppError) -> Self {
        StoreError::Refused(error)
    }
}
```

`impl From<sqlx::Error> for StoreError` teaches `?` something: when a function returns `StoreError` and the database fails,
`?` converts the error by itself. You no longer need a `map_err` at every query.

```rust
/// A row of the table, as the database gives it.
#[derive(FromRow)]
struct Row {
    day: String,
    value: u32,
    new_meter: bool,
}

impl Row {
    /// The database is outside too: its text becomes a day only after the check.
    fn into_reading(self) -> Result<Reading, StoreError> {
        let Some(day) = Day::parse(&self.day) else {
            return Err(StoreError::Damaged(self.day));
        };
        let kind = if self.new_meter {
            Kind::NewMeter
        } else {
            Kind::Ordinary
        };
        Ok(Reading {
            day,
            value: self.value,
            kind,
        })
    }
}

/// Open the database file, make it if it is missing, and bring its tables up to date.
pub async fn open(path: &str) -> Result<SqlitePool, StoreError> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(sqlx::Error::from)?;
    Ok(pool)
}

/// All readings, the oldest first.
pub async fn all(pool: &SqlitePool) -> Result<Vec<Reading>, StoreError> {
    let rows: Vec<Row> = sqlx::query_as("SELECT day, value, new_meter FROM readings ORDER BY day")
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(Row::into_reading).collect()
}
```

- `FromRow` fills the struct from the columns with the same names.
- The database is outside too: another program may have written into the file. So the text becomes a `Day` only through
  `parse`.
- `SqlitePool` keeps a few connections open and lends them out. Cloning it is cheap; all clones share the same connections.

### Step 3: all or nothing

```rust
/// What happened to a reading.
#[derive(Debug, PartialEq)]
pub enum Stored {
    Added,
    AlreadyThere,
}

/// Store one reading. The same reading again changes nothing.
pub async fn put(pool: &SqlitePool, reading: &Reading) -> Result<Stored, StoreError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let stored = put_one(&mut tx, reading).await?;
    tx.commit().await?;
    Ok(stored)
}

/// Store all `readings` or none of them. Returns how many are new.
pub async fn import(pool: &SqlitePool, readings: &[Reading]) -> Result<usize, StoreError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let mut added = 0;
    for reading in readings {
        if put_one(&mut tx, reading).await? == Stored::Added {
            added += 1;
        }
    }
    tx.commit().await?;
    Ok(added)
}

async fn put_one(db: &mut SqliteConnection, reading: &Reading) -> Result<Stored, StoreError> {
    let same_day: Option<Row> =
        sqlx::query_as("SELECT day, value, new_meter FROM readings WHERE day = ?")
            .bind(reading.day.to_string())
            .fetch_optional(&mut *db)
            .await?;
    if let Some(row) = same_day
        && row.into_reading()? == *reading
    {
        return Ok(Stored::AlreadyThere);
    }
    let last: Option<Row> =
        sqlx::query_as("SELECT day, value, new_meter FROM readings ORDER BY day DESC LIMIT 1")
            .fetch_optional(&mut *db)
            .await?;
    let last = last.map(Row::into_reading).transpose()?;
    check_next(last.as_ref(), reading)?;
    sqlx::query("INSERT INTO readings (day, value, new_meter) VALUES (?, ?, ?)")
        .bind(reading.day.to_string())
        .bind(reading.value)
        .bind(reading.kind == Kind::NewMeter)
        .execute(&mut *db)
        .await?;
    Ok(Stored::Added)
}
```

- **`?` in the SQL text is a place for a value**, and `bind` fills it. The value travels apart from the text. Never glue it
  in with `format!`: a value such as `x' OR '1'='1` would become a part of the command. That is **SQL injection**.
- A **transaction** makes several steps one. Only `commit` makes them stay. If the function leaves early, through `?` or
  because the power goes out, everything since `begin` is undone.
- `BEGIN IMMEDIATE` says "I am going to write" right at the start. Then no other request can write between our look at the
  last reading and our `INSERT`. You will see below what happens without it.
- `fetch_all`, `fetch_optional` and `fetch_one` say how many rows you expect.
- `transpose` turns an `Option<Result<..>>` into a `Result<Option<..>>`, so that `?` can be used.

`src/bin/server/main.rs` begins with one command:

```rust
mod store;

use std::env;
use std::process::ExitCode;

use meterbook::{exit_code, load};

use store::StoreError;
```

```rust
/// What to tell the user, and the exit code.
type Stop = (String, u8);

fn stop(error: &StoreError) -> Stop {
    let code = match error {
        StoreError::Refused(error) => exit_code(error),
        StoreError::Database(_) | StoreError::Damaged(_) => 1,
    };
    (error.to_string(), code)
}

async fn import(database: &str, file: &str) -> Result<(), StoreError> {
    let readings = load(file)?;
    let pool = store::open(database).await?;
    let added = store::import(&pool, &readings).await?;
    println!("{added} new, {} already there", readings.len() - added);
    Ok(())
}
```

```rust
async fn run(args: &[String]) -> Result<(), Stop> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [database, "import", file] => import(database, file).await.map_err(|error| stop(&error)),
        _ => Err(("usage: <database> import <file>".to_string(), 2)),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err((message, code)) => {
            eprintln!("error: {message}");
            ExitCode::from(code)
        }
    }
}
```

```bash
cargo run --bin server -- readings.db import readings.txt
```

```text
9 new, 0 already there
```

(Your own number of lines, of course.) The compiler warns that `all` and `put` are not used yet. The next step uses them.

### Step 4: the routes

```rust
/// A reading as JSON.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadingJson {
    day: String,
    value: u32,
    #[serde(default)]
    new: bool,
}

impl From<&Reading> for ReadingJson {
    fn from(reading: &Reading) -> Self {
        Self {
            day: reading.day.to_string(),
            value: reading.value,
            new: reading.kind == Kind::NewMeter,
        }
    }
}
```

One type for every way a request can fail, and one place that turns it into an answer:

```rust
/// Every way in which a request can fail.
enum ApiError {
    /// The JSON was read, but this is not a day.
    NotADay(String),
    Store(StoreError),
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        ApiError::Store(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotADay(day) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("`{day}` is not a day, write it as 2026-03-31"),
            ),
            ApiError::Store(StoreError::Refused(error)) => (StatusCode::CONFLICT, describe(&error)),
            // What exactly failed is for the log, not for the client.
            ApiError::Store(error) => {
                eprintln!("error: {error}");
                let message = "the server failed, see its log".to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, message)
            }
        };
        (status, message).into_response()
    }
}
```

`IntoResponse` is the trait that axum asks of everything a handler returns. As `ApiError` has it now, handlers may return a
`Result` and use `?`. **What exactly failed in the database is written to the log.** The client gets a plain sentence, because
such texts tell strangers the names of your tables.

```rust
async fn get_readings(State(pool): State<SqlitePool>) -> Result<Json<Vec<ReadingJson>>, ApiError> {
    let readings = store::all(&pool).await?;
    Ok(Json(readings.iter().map(ReadingJson::from).collect()))
}

async fn add_reading(
    State(pool): State<SqlitePool>,
    Json(input): Json<ReadingJson>,
) -> Result<(StatusCode, Json<ReadingJson>), ApiError> {
    let Some(day) = Day::parse(&input.day) else {
        return Err(ApiError::NotADay(input.day));
    };
    let kind = if input.new {
        Kind::NewMeter
    } else {
        Kind::Ordinary
    };
    let reading = Reading {
        day,
        value: input.value,
        kind,
    };
    let status = match store::put(&pool, &reading).await? {
        Stored::Added => StatusCode::CREATED,
        Stored::AlreadyThere => StatusCode::OK,
    };
    Ok((status, Json(ReadingJson::from(&reading))))
}

async fn get_report(State(pool): State<SqlitePool>) -> Result<String, ApiError> {
    let readings = store::all(&pool).await?;
    Ok(report(&readings).join("\n"))
}

fn app(pool: SqlitePool) -> Router {
    Router::new()
        .route("/readings", get(get_readings).post(add_reading))
        .route("/report", get(get_report))
        .with_state(pool)
}
```

Compare with your first server: no `Arc<Mutex<...>>` any more. The database is what the requests share, and it lets them write
one after the other.

```rust
async fn serve(database: &str) -> Result<(), Stop> {
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    let failed = |error| (format!("cannot serve: {error}"), 1);
    let listener = TcpListener::bind("127.0.0.1:3000").await.map_err(failed)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(pool)).await.map_err(failed)
}
```

In `run`, add the arm:

```rust
        [database, "serve"] => serve(database).await,
```

and let the usage line say `import <file> | serve`. The top of the file is now:

```rust
mod store;

use std::env;
use std::process::ExitCode;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use meterbook::day::Day;
use meterbook::{Kind, Reading, describe, exit_code, load, report};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::net::TcpListener;

use store::{StoreError, Stored};
```

[Who answers a request, and with which code](pictures.yaml#request)

> A notary writes the sale of a house into the register only when all have signed; if one of them leaves, the page is torn
> up, and nothing has happened. That is a transaction. If you come back with the same paper, the notary says: "it is in the
> register already". Where the picture breaks: a notary notices when something is odd. The database checks
> only what you have written into the table and into your code.

## 4. Break it

**Take away `IMMEDIATE`.** In `put`, write `pool.begin()` instead of `pool.begin_with("BEGIN IMMEDIATE")`. Everything seems to
work, one request at a time. The test `many_clients_at_once_do_not_break_the_rules` in
[`code/src/main.rs`](code/src/main.rs) sends 28 requests at once, and then the server answers some of them with 500:

```text
error: the database failed: error returned from database: (code: 5) database is locked
```

Two transactions have both read, and now both want to write. Each would have to wait until the other one is finished, so
SQLite refuses one of them. You do not find such a mistake by trying things out by hand.

**Change a migration that has run.** In `0001_readings.sql`, rename `value` to `units` and start the program:

```text
error: the database failed: migration 1 was previously applied but has been modified
```

Good: otherwise your database and a new one would differ, and nobody would know. Undo it. A change of the tables is always a
**new** file, `0002_...sql`.

**Build SQL with `format!`.** sqlx accepts only text that stands in your source code:

```text
error[E0277]: dynamic SQL strings should be audited for possible injections
```

## Short rules

- Values go into SQL through `bind`, always.
- Steps that belong together go into one transaction. If you read first and then write: `BEGIN IMMEDIATE`.
- Make it harmless to send the same request twice.
- Rules live in your code, and the most important ones in the table too (`PRIMARY KEY`, `CHECK`, `NOT NULL`).
- Never edit a migration that has run anywhere.
- Details of an error into the log, a plain sentence to the client.
- If the client must not choose a field, such as an `id`, then it does not belong into the type for incoming data.

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): a small service for notes, from the status codes to a list that is stored
completely or not at all. The tests call the routes without a network.

Three things that the given code uses:

- `thiserror` is a crate that writes `Display` and `From` for an error type. Its `#[from]` stands for the `impl From` that you
  have just written by hand.
- `Path(id)` takes the number out of a path such as `/notes/5`.
- `INSERT ... RETURNING id, text` gives back the row it has made, so `query_as` works with it too.

```bash
cargo test -p backend -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- The next block of the course makes this a service for others: settings, logs, health, a clean stop.
- Optional: "Errors, deeper", when an error should keep its cause for the log.
