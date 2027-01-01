# Release without fear

> **You need first:** [A service for real users](../service/en.md).

Your service runs, and people have put their data into it. Now you have a better version. Starting it is one command. But what if it is
bad? The program is quickly replaced. The data is not.

**In short:** make a backup and check it, change the tables only by adding, and try the way back *before* you need it.

**New here:** `VACUUM INTO`, a check of a backup, a second migration, two releases on one database.

This block is optional. Take it before you change the tables of a service that others use. A *release* here is a version that you give to
others, not the `--release` of Cargo.

## 1. Run it

The example is a small store for meter readings, in two releases. Release 1 is the `old` one. Release 2 can also store a note. Both use the
file `store.db`:

```bash
cargo run -q -p release --example old -- store.db 2026-01-04 1200
cargo run -q -p release --example old -- store.db 2026-01-18 1262
```

```text
release 1: 1 readings
release 1: 2 readings
```

Now the change to release 2, with a backup first:

```bash
cargo run -q -p release -- store.db backup before.db
cargo run -q -p release -- before.db check
cargo run -q -p release -- store.db add 2026-02-01 1330 "cold week"
cargo run -q -p release -- store.db list
```

```text
written to before.db
sound, 2 readings
2026-01-04 1200
2026-01-18 1262
2026-02-01 1330 (cold week)
```

## 2. Predict

Release 2 turns out to be bad, and you want release 1 back.

1. What does release 1 say when you start it with `store.db` now?
2. And if you put `before.db` in the place of `store.db`: what is missing then?

Try the first one:

```bash
cargo run -q -p release --example old -- store.db
```

<details>
<summary>The answers</summary>

1. `Error: Migrate(VersionMissing(2))`. The database has seen a migration that release 1 does not know, so it refuses to start. The way back
   is closed, and nobody noticed until it was needed.
2. The reading of 1 February. A backup brings back the state of *then*. All that was written later is lost.

</details>

Before you go on, delete both files: `store.db` and `before.db`.

## 3. Build

You write both releases, and you open the way back. A package of its own:

```bash
cargo new store
cd store
cargo add sqlx@0.9.1 --no-default-features --features macros,migrate,runtime-tokio,sqlite
cargo add tokio@1.54.2 --no-default-features --features macros,rt-multi-thread
```

### Step 1: release 1

The table, in `migrations/0001_readings.sql`:

```sql
CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0)
);
```

`build.rs` next to `Cargo.toml`, as in your server:

```rust
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

And `src/main.rs`:

```rust
use std::env;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

async fn open(path: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    Ok(pool)
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(path) = args.first() else {
        eprintln!("usage: <database> [<day> <value>]");
        return Ok(());
    };
    let pool = open(path).await?;
    if args.len() == 3 {
        sqlx::query("INSERT INTO readings (day, value) VALUES (?, ?)")
            .bind(&args[1])
            .bind(&args[2])
            .execute(&pool)
            .await?;
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM readings")
        .fetch_one(&pool)
        .await?;
    println!("release 1: {count} readings");
    Ok(())
}
```

Build it, and keep the finished program under another name. It plays the release that is out there:

```bash
cargo build
cp target/debug/store old-store
./old-store my.db 2026-01-04 1200
./old-store my.db 2026-01-18 1262
```

### Step 2: a backup, and a look into it

Now `src/main.rs` becomes release 2. Everything from here on replaces what was there. First the top of the file and the backup:

```rust
use std::env;
use std::process::ExitCode;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

/// Write a copy of the database into a new file, also while others are using it.
/// It does not call `open`: a backup has to show what was there, before any migration.
async fn backup(path: &str, file: &str) -> Result<(), sqlx::Error> {
    let pool = SqlitePool::connect_with(SqliteConnectOptions::new().filename(path)).await?;
    sqlx::query("VACUUM INTO ?")
        .bind(file)
        .execute(&pool)
        .await?;
    Ok(())
}
```

Why not simply copy the file? Somebody could be writing at that moment, and the copy would be half old and half new. `VACUUM INTO` asks the
database itself for a copy, and it gets one consistent state. If the target file already exists with something in it, the command fails: no
backup is overwritten by accident.

A backup that nobody has opened is only a hope:

```rust
/// Is this file a sound database? Returns how many readings are in it.
async fn check(file: &str) -> Result<i64, sqlx::Error> {
    let options = SqliteConnectOptions::new().filename(file).read_only(true);
    let pool = SqlitePool::connect_with(options).await?;
    let verdict: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&pool)
        .await?;
    if verdict != "ok" {
        return Err(sqlx::Error::Protocol(verdict));
    }
    sqlx::query_scalar("SELECT count(*) FROM readings")
        .fetch_one(&pool)
        .await
}
```

`PRAGMA integrity_check` lets SQLite look through the whole file. The number of readings tells you that it is not a sound but *empty*
database. `read_only` makes sure that checking changes nothing.

### Step 3: a change that only adds

A second migration, `migrations/0002_note.sql`:

```sql
ALTER TABLE readings ADD COLUMN note TEXT;
```

Release 1 writes rows without a note. They are still accepted, because the new column may be empty. That is the rule for tables that two
releases use: **add, and take nothing away**. With `NOT NULL` the column would need a `DEFAULT` too.

```rust
async fn add(
    pool: &SqlitePool,
    day: &str,
    value: u32,
    note: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO readings (day, value, note) VALUES (?, ?, ?)")
        .bind(day)
        .bind(value)
        .bind(note)
        .execute(pool)
        .await?;
    Ok(())
}

async fn list(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String, u32, Option<String>)> =
        sqlx::query_as("SELECT day, value, note FROM readings ORDER BY day")
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(day, value, note)| match note {
            Some(note) => format!("{day} {value} ({note})"),
            None => format!("{day} {value}"),
        })
        .collect())
}
```

### Step 4: leave the way back open

```rust
/// Open the database file, make it if it is missing, and bring its tables up to date.
async fn open(path: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    let mut migrator = sqlx::migrate!("./migrations");
    // A newer release may have been here. Its migrations only add, so this program can still work.
    migrator.set_ignore_missing(true);
    migrator.run(&pool).await?;
    Ok(pool)
}
```

`set_ignore_missing(true)` says: if the database has seen migrations that I do not know, go on all the same. This is only right as long as all
migrations add and nothing else.

But look who needs this line: the *old* release does. It must be in there before the new one comes. So put these three lines into release 1 as
well. In your package that means: go back to the `main.rs` of step 1, take `0002_note.sql` out of the folder for a moment, change `open`,
build, and copy the program to `old-store` again. Then put release 2's code back into `src/main.rs`, and
`0002_note.sql` back into the folder.

### Step 5: the commands

```rust
async fn run(args: &[&str]) -> Result<Vec<String>, String> {
    let failed = |error: sqlx::Error| error.to_string();
    match args {
        [file, "check"] => {
            let count = check(file).await.map_err(failed)?;
            Ok(vec![format!("sound, {count} readings")])
        }
        [path, "add", day, value, note @ ..] if note.len() <= 1 => {
            let value = value
                .parse()
                .map_err(|_| format!("`{value}` is not a number"))?;
            let pool = open(path).await.map_err(failed)?;
            add(&pool, day, value, note.first().copied())
                .await
                .map_err(failed)?;
            Ok(Vec::new())
        }
        [path, "list"] => list(&open(path).await.map_err(failed)?)
            .await
            .map_err(failed),
        [path, "backup", file] => {
            backup(path, file).await.map_err(failed)?;
            Ok(vec![format!("written to {file}")])
        }
        _ => Err(
            "usage: <database> add <day> <value> [note] | list | backup <file> | check".to_string(),
        ),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args).await {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
```

### Step 6: rehearse the release

```bash
cargo build
target/debug/store my.db backup before.db
target/debug/store before.db check
target/debug/store my.db add 2026-02-01 1330 "cold week"
./old-store my.db 2026-02-15 1385
target/debug/store my.db list
```

```text
written to before.db
sound, 2 readings
release 1: 4 readings
2026-01-04 1200
2026-01-18 1262
2026-02-01 1330 (cold week)
2026-02-15 1385
```

The old release works on the new table, and nothing is lost. That is your way back: **the old program, and the database as it is**. The
backup is for the other case, when the data itself is broken.

[Which way back?](pictures.yaml#way-back)

> Movers carry your things into a new flat. You keep the keys to the old one until the first night went well, and you photograph the
> cupboards before anybody packs. Where the picture breaks: things can be carried back. What was written after the backup cannot be got out
> of the photograph.

## 4. Break it

**Take something away.** `value` is not a good name, you think, and write `migrations/0003_units.sql`:

```sql
ALTER TABLE readings RENAME COLUMN value TO units;
```

Make a backup first, `target/debug/store my.db backup before3.db`, and then `cargo build`. Now start both:

```text
$ target/debug/store my.db list
error: error returned from database: (code: 1) no such column: value
$ ./old-store my.db 2026-03-01 1437
Error: Database(SqliteError { code: 1, message: "table readings has no column named value" })
```

You could repair the new release. The old one is out there and cannot be repaired. One line has closed the way back. Now only the backup
helps. Delete `0003_units.sql`, put `before3.db` in the place of `my.db`, and build again.

And if a column really needs a new name? Then in several releases: add the new column, write both, read the new one, and drop the old one
when no old release runs any more.

**Damage a backup.** Write a few words into a file `bad.db` and check it:

```text
error: error returned from database: (code: 26) file is not a database
```

## Who changes the tables

Every program here calls `migrate` when it opens the database. With one copy on one machine that is fine. With several
copies that start together it is not: each sees that step 2 is missing, and each tries to do it. One of them fails and
does not start. `sqlx` takes a lock against this for PostgreSQL and MySQL, but not for SQLite. A long migration also
holds up every start, and a failed one looks like a broken program.

So in a service a change of the tables is a **step of the release**: one command, run once, after the backup and before
the new copies. A starting program only looks, and stops with a clear message when the tables are too old:

```rust
/// The migrations that this program needs and the database has not seen. It changes nothing.
async fn missing(path: &str) -> Result<Vec<i64>, sqlx::Error> {
    let options = SqliteConnectOptions::new().filename(path).read_only(true);
    let pool = SqlitePool::connect_with(options).await?;
    let has_history: bool = sqlx::query_scalar(
        "SELECT count(*) > 0 FROM sqlite_master WHERE name = '_sqlx_migrations'",
    )
    .fetch_one(&pool)
    .await?;
    let applied: Vec<i64> = if has_history {
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success")
            .fetch_all(&pool)
            .await?
    } else {
        Vec::new()
    };
    Ok(sqlx::migrate!("./migrations")
        .iter()
        .map(|migration| migration.version)
        .filter(|version| !applied.contains(version))
        .collect())
}
```

The commands `migrate` and `start` are in [`code/examples/migrate.rs`](code/examples/migrate.rs):

```bash
cargo run -q -p release --example old -- tables.db 2026-01-04 1200
cargo run -q -p release --example migrate -- tables.db start
cargo run -q -p release --example migrate -- tables.db migrate
cargo run -q -p release --example migrate -- tables.db start
```

```text
release 1: 1 readings
error: the database lacks migrations [2]: run `migrate` first
the tables are up to date
starting
```

Delete `tables.db` afterwards.

## Short rules

- The order of a release: tests, backup, check of the backup, migration, start, watch, and go back at the first bad sign.
- **Decide before the release what a bad sign is.** Afterwards everybody hopes.
- A migration adds. Taking away comes in a later release.
- The way back is the old program. The backup is for broken data, and it costs all that came after it.
- A backup counts only when you have opened it. Keep one on another machine too.

## 5. Your turn

Five tasks in [`code/src/lib.rs`](code/src/lib.rs): does the old release survive a migration, was a newer release here, which backups may
go, should you go back, and what does a backup lack?

```bash
cargo test -p release -- --ignored
```

Then give your own service a `backup` command, and rehearse its next release in the same way. Stuck? There are [hints](hints.en.md); open
one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- The step-by-step way to rename is called *expand and contract*, or *parallel change*.
- With a container the old release is the old image. Keep it, and note its digest.
- Several servers on one database are updated one after the other. Then two releases work at the same time, even if all goes well, and the
  rule "only add" is no longer just for emergencies.
