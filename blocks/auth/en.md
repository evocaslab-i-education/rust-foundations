# Who may do what

> **You need first:** [Backend](../backend/en.md), [Concurrency and async](../concurrency/en.md).

So far your server answers anyone who can reach it. On your own computer that is fine. As soon as other machines reach it,
anyone could read when you are at home, and send false readings.

**In short:** every request brings a secret key. The server keeps only a digest of it. A handler asks for a *checked* caller as
an argument, so without a good key it does not even run.

**New here:** random keys, SHA-256 and Argon2, your own extractor for axum, 401 and 403, a login that ends by itself.

This block is optional. Take it when somebody other than you can reach your server.

## 1. Run it

Make a database with readings, and a key for a display that may only read:

```bash
mkdir -p target
cargo run -p auth -- target/auth.db import blocks/auth/code/data/readings.txt
cargo run -p auth -- target/auth.db add-key display read
```

```text
mb_7e32...75cd
Keep it now: it is not stored and cannot be shown again.
```

Your key is different and longer: 64 characters after `mb_`. Copy it. Then start the server:

```bash
cargo run -p auth -- target/auth.db serve
```

In a second terminal, first without a key, then with yours:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report -H 'authorization: Bearer mb_...'
```

The first one gets `a valid key is needed (401)`, the second one the report.

## 2. Predict

The display's key may only read. What does the server answer if you send a reading with it: 401, 403 or 201? And what will you
find if you search the file `target/auth.db` for your key?

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'authorization: Bearer mb_...' -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
```

<details>
<summary>The answers</summary>

```text
this key may only read (403)
```

401 means "I do not know who you are", 403 "I know you, and you may not do this". With 401 another key can help, with 403 the
same person will always hear no.

You will not find the key in the file. Whoever steals the database cannot get in with it.

</details>

## 3. Build

Go on in the server of your `meterbook`.

```bash
cargo add sha2@0.11.3 --no-default-features
cargo add getrandom@0.4.4
cargo add argon2@0.6.0
```

### Step 1: a key that you do not keep

A new migration, `migrations/0002_keys.sql`:

```sql
CREATE TABLE keys (
    digest BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    may_write BOOLEAN NOT NULL,
    expires_at INTEGER
);
```

In `store.rs`, `StoreError` gets one more case, `Secret(String)`, and in its `Display`:

```rust
            StoreError::Secret(text) => write!(f, "a secret failed: {text}"),
```

Then a new file, `keys.rs`:

```rust
//! Keys that open the server. The database knows only their digests.

use std::fmt::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};

use crate::store::StoreError;

/// A secret: whoever has it may come in. It is shown once and never stored.
pub struct Token(String);

impl Token {
    /// 32 random bytes from the operating system, written as text.
    pub fn new() -> Result<Token, StoreError> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|error| StoreError::Secret(error.to_string()))?;
        let mut text = String::from("mb_");
        for byte in bytes {
            // Writing into a `String` cannot fail.
            let _ = write!(text, "{byte:02x}");
        }
        Ok(Token(text))
    }

    /// The token in an `Authorization` header: `Bearer mb_...`.
    pub fn from_header(header: &str) -> Option<Token> {
        let (scheme, token) = header.split_once(' ')?;
        scheme
            .eq_ignore_ascii_case("bearer")
            .then(|| Token(token.trim().to_string()))
    }

    /// The text itself. Call this only to hand the token over to its owner.
    pub fn reveal(&self) -> &str {
        &self.0
    }

    /// What the database may know: from this nobody gets back to the token.
    fn digest(&self) -> Vec<u8> {
        Sha256::digest(self.0.as_bytes()).to_vec()
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Token(hidden)")
    }
}
```

- **The randomness comes from the operating system.** 32 bytes are so many possibilities that nobody will ever guess one. A
  counter, the time or a generator with a fixed start can be guessed.
- `{byte:02x}` writes a byte as two hexadecimal digits.
- **SHA-256** makes a *digest*: always the same 32 bytes for the same text, and no way back from the digest to the text.
- `Debug` is written by hand. Even if a token ends up in a log line, only `Token(hidden)` stands there. The one way to the text
  is called `reveal`, so you can search your code for it.

```rust
/// Somebody whose key we have checked.
#[derive(Debug, PartialEq, FromRow)]
pub struct Caller {
    pub name: String,
    pub may_write: bool,
}

/// Seconds since 1970.
pub fn now() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
}

/// Make a key for `caller`. `expires_at` is `None` for a key that is good until it is taken back.
pub async fn give(
    pool: &SqlitePool,
    caller: &Caller,
    expires_at: Option<i64>,
) -> Result<Token, StoreError> {
    let token = Token::new()?;
    sqlx::query("INSERT INTO keys (digest, name, may_write, expires_at) VALUES (?, ?, ?, ?)")
        .bind(token.digest())
        .bind(&caller.name)
        .bind(caller.may_write)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(token)
}

/// Whose key is this? `None` if nobody has it, if it was taken back or is too old.
pub async fn check(pool: &SqlitePool, token: &Token) -> Result<Option<Caller>, StoreError> {
    let caller = sqlx::query_as(
        "SELECT name, may_write FROM keys
         WHERE digest = ? AND (expires_at IS NULL OR expires_at > ?)",
    )
    .bind(token.digest())
    .bind(now())
    .fetch_optional(pool)
    .await?;
    Ok(caller)
}

/// Take back all keys of `name`. Returns how many there were.
pub async fn take_back(pool: &SqlitePool, name: &str) -> Result<u64, StoreError> {
    let done = sqlx::query("DELETE FROM keys WHERE name = ?")
        .bind(name)
        .execute(pool)
        .await?;
    Ok(done.rows_affected())
}
```

- `Option` in `expires_at`: a key for a device has no end, a login will have one.
- `check` looks for the *digest*. So the comparison tells nothing about the key itself, however long it takes.
- An unknown key, an old one and one that was taken back all give `None`. A stranger does not learn which it was.

In `main.rs`, with `mod keys;` and `use keys::{Caller, Token};`, two commands:

```rust
/// Make a key that is good until it is taken back, and show it once.
async fn add_key(database: &str, name: &str, may_write: bool) -> Result<(), StoreError> {
    let pool = store::open(database).await?;
    let caller = Caller {
        name: name.to_string(),
        may_write,
    };
    let token = keys::give(&pool, &caller, None).await?;
    println!("{}", token.reveal());
    eprintln!("Keep it now: it is not stored and cannot be shown again.");
    Ok(())
}

async fn take_back(database: &str, name: &str) -> Result<(), StoreError> {
    let pool = store::open(database).await?;
    println!("{} taken back", keys::take_back(&pool, name).await?);
    Ok(())
}
```

```rust
        [database, "add-key", name, how @ ("read" | "write")] => {
            add_key(database, name, how == "write")
                .await
                .map_err(|error| stop(&error))
        }
        [database, "take-back", name] => take_back(database, name)
            .await
            .map_err(|error| stop(&error)),
```

`how @ ("read" | "write")` matches one of the two words and keeps it under the name `how`.

### Step 2: a handler that asks for a caller

`ApiError` gets the cases `WhoAreYou` and `ReadOnly`, and the enum becomes `pub`. In its `into_response`:

```rust
            ApiError::WhoAreYou => {
                let hint = [(header::WWW_AUTHENTICATE, "Bearer")];
                return (StatusCode::UNAUTHORIZED, hint, "a valid key is needed").into_response();
            }
            ApiError::ReadOnly => (StatusCode::FORBIDDEN, "this key may only read".to_string()),
```

You know extractors: `State(pool)` and `Json(input)` take something out of a request, before the handler runs. Now write your own:

```rust
/// A handler that takes a `Caller` runs only for somebody with a good key.
impl FromRequestParts<SqlitePool> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &SqlitePool,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(Token::from_header)
            .ok_or(ApiError::WhoAreYou)?;
        keys::check(pool, &token).await?.ok_or(ApiError::WhoAreYou)
    }
}
```

Imports: `axum::extract::FromRequestParts`, `axum::http::request::Parts` and `axum::http::header`. Now a handler only has to say
that it needs a caller:

```rust
async fn get_report(_caller: Caller, State(pool): State<SqlitePool>) -> Result<String, ApiError> {
```

Do the same in `get_readings`. If the key is not good, axum sends the `Rejection` and never calls the handler. It is the idea you
know from "parse, don't validate": **whoever holds a `Caller` has been checked.**

### Step 3: reading is not writing

```rust
/// Somebody who may also write.
struct Writer(Caller);

impl FromRequestParts<SqlitePool> for Writer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &SqlitePool,
    ) -> Result<Self, Self::Rejection> {
        let caller = Caller::from_request_parts(parts, pool).await?;
        if caller.may_write {
            Ok(Writer(caller))
        } else {
            Err(ApiError::ReadOnly)
        }
    }
}
```

In `add_reading` the first argument is now `Writer(caller): Writer`, and when a reading was added:

```rust
    let status = match store::put(&pool, &reading).await? {
        Stored::Added => {
            println!("{} added the reading of {}", caller.name, reading.day);
            StatusCode::CREATED
        }
        Stored::AlreadyThere => StatusCode::OK,
    };
```

Later you will want to know who sent a wrong value. So log the *name* of the key. The key itself never belongs into a log.

### Step 4: a person logs in

A person cannot remember 64 random characters. A person has a password, and passwords can be guessed: people choose words and
use them in many places. A thief with your database would try millions of them on each digest, and SHA-256 is made to be fast. So
passwords need a hash that is **slow on purpose**: Argon2.

`migrations/0003_people.sql`:

```sql
CREATE TABLE people (
    name TEXT PRIMARY KEY NOT NULL,
    password_hash TEXT NOT NULL
);
```

`people.rs`:

```rust
//! People and their passwords.

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use sqlx::SqlitePool;

use crate::keys::{Caller, Token, give, now, take_back};
use crate::store::StoreError;

/// The shortest password we take.
pub const SHORTEST: usize = 15;
/// How long a login is good: eight hours.
pub const SESSION_SECONDS: i64 = 8 * 60 * 60;

fn secret(error: &impl ToString) -> StoreError {
    StoreError::Secret(error.to_string())
}

/// A slow hash with a random salt. The text also holds the salt and the settings.
fn hash(password: &str) -> Result<String, StoreError> {
    let hash = Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|error| secret(&error))?;
    Ok(hash.to_string())
}

/// Is this the password from which `stored` was made?
fn matches(password: &str, stored: &str) -> Result<bool, StoreError> {
    let stored = PasswordHash::new(stored).map_err(|error| secret(&error))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &stored)
        .is_ok())
}

/// Add a person, or give them a new password. Then the keys they had are good no more.
pub async fn add(pool: &SqlitePool, name: &str, password: &str) -> Result<(), StoreError> {
    sqlx::query(
        "INSERT INTO people (name, password_hash) VALUES (?, ?)
         ON CONFLICT (name) DO UPDATE SET password_hash = excluded.password_hash",
    )
    .bind(name)
    .bind(hash(password)?)
    .execute(pool)
    .await?;
    take_back(pool, name).await?;
    Ok(())
}

/// A key for some hours if the password is right. `None` does not say what was wrong.
pub async fn login(
    pool: &SqlitePool,
    name: &str,
    password: String,
) -> Result<Option<Token>, StoreError> {
    let stored: Option<String> =
        sqlx::query_scalar("SELECT password_hash FROM people WHERE name = ?")
            .bind(name)
            .fetch_optional(pool)
            .await?;
    // The hash is slow on purpose, so it must not hold up the other tasks.
    let right = tokio::task::spawn_blocking(move || match stored {
        Some(stored) => matches(&password, &stored),
        // The same work for a name that we do not know: the time must not give it away.
        None => hash(&password).map(|_| false),
    })
    .await
    .map_err(|error| secret(&error))??;
    if !right {
        return Ok(None);
    }
    let caller = Caller {
        name: name.to_string(),
        may_write: true,
    };
    let token = give(pool, &caller, Some(now() + SESSION_SECONDS)).await?;
    Ok(Some(token))
}
```

- `hash_password` adds a random *salt*, so that two people with the same password get different texts. The salt and the settings
  stand in the text too; that is why `verify_password` needs nothing else.
- Argon2 needs time and about 19 MiB of memory. `spawn_blocking` moves this work off the threads of the tasks.
- **An unknown name costs the same work as a wrong password**, and gets the same answer. Otherwise anyone could find out who has
  an account.
- After the login the person gets a key like the others, only with an end. So the rest of the server stays as it is. A new
  password takes back the old keys.

In `main.rs` a route that asks for no caller, and `LoginFailed` in `ApiError` with the status 401 and the text
`the name or the password is wrong`:

```rust
/// What a person sends to log in. No `Debug`: a password must not get into a log.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Login {
    name: String,
    password: String,
}

/// The new key, and for how many seconds it is good.
#[derive(Serialize)]
struct Session {
    token: String,
    seconds: i64,
}

async fn login(
    State(pool): State<SqlitePool>,
    Json(input): Json<Login>,
) -> Result<Json<Session>, ApiError> {
    let token = people::login(&pool, &input.name, input.password)
        .await?
        .ok_or(ApiError::LoginFailed)?;
    Ok(Json(Session {
        token: token.reveal().to_string(),
        seconds: people::SESSION_SECONDS,
    }))
}
```

```rust
        .route("/login", post(login))
```

And a command for a new person:

```rust
/// The password comes from the input and not from the command, which the shell would remember.
async fn add_person(database: &str, name: &str) -> Result<(), Stop> {
    eprintln!("password for {name}:");
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|error| (format!("cannot read the password: {error}"), 1))?;
    let password = line.trim_end_matches(['\r', '\n']);
    if password.chars().count() < people::SHORTEST {
        let message = format!("a password needs at least {} characters", people::SHORTEST);
        return Err((message, 2));
    }
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    people::add(&pool, name, password)
        .await
        .map_err(|error| stop(&error))?;
    println!("{name} may log in");
    Ok(())
}
```

```rust
        [database, "add-person", name] => add_person(database, name).await,
```

```bash
cargo run --bin server -- readings.db add-person ada
cargo run --bin server -- readings.db serve
```

```bash
curl http://127.0.0.1:3000/login -H 'content-type: application/json' -d '{"name":"ada","password":"correct horse battery"}'
```

```text
{"token":"mb_01d8...5132","seconds":28800}
```

[What a request goes through before a handler runs](pictures.yaml#checks)

> At a hotel you show your passport once, at the reception (the login), and get a key card. The card opens your room and the
> pool, but not the kitchen (403). It stops working at noon on the last day, and if you lose it, the reception blocks it. Where the
> picture breaks: you notice when a card is gone. A key made of text can be copied, and you still have yours. That is why keys
> get an end, and why you must be able to take them back.

## 4. Break it

**Forget the caller.** Delete `_caller: Caller,` from `get_report`. Everything compiles, and the report is open to all. The
compiler checks what you ask for; it cannot know what you forgot. Therefore a test goes through all the routes without a key,
`no_route_answers_without_a_key` in [`code/src/main.rs`](code/src/main.rs):

```text
assertion `left == right` failed: GET /report with None: nothing to compare yet
  left: 200
 right: 401
```

**Give the unknown name away.** In `login`, answer `None => Ok(false)` without hashing. Then ask for the time:

```bash
curl -w ' %{time_total}\n' http://127.0.0.1:3000/login -H 'content-type: application/json' -d '{"name":"alan","password":"wrong horse battery"}'
```

```text
alan: the name or the password is wrong 0.002061
ada:  the name or the password is wrong 0.426044
```

The answers are the same, the times are not. (A program built with `--release` is faster, but the difference stays.)

**Put a token into a log.** `println!("{token:?}")` prints `Token(hidden)`. Now try `println!("{token}")`: it does not compile, because
`Token` has no `Display`.

## Short rules

- Keys: random, from the operating system. The database gets a digest, the owner sees the key once.
- Passwords: Argon2, never SHA-256, never your own invention. At least 15 characters, and no rules about special characters.
- Everything that opens a door has an end or can be taken back.
- 401: who are you? 403: not you. Same answer, same work for all kinds of failed login.
- Ask not only *who* it is but also *whose* thing it is. If somebody changes the number in the address, they must not see
  the data of others. Then answer 404, as if the thing did not exist.
- Logs hold names, never keys or passwords.
- **Keys and passwords only travel over HTTPS.** Over plain HTTP everybody on the way can read them. Usually a proxy in front of the
  server does this part.
- Limit failed logins. This server does not do that yet; exercises 6 and 7 are about it. Do not put it on the open internet
  before that.

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): the lockers from which people fetch their parcels. A code that must not be
seen, a header, a digest, who may see and open which parcel, and a pause after three wrong codes.

```bash
cargo test -p auth -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- In a browser a login usually travels in a cookie with `HttpOnly`, `Secure` and `SameSite`, so that scripts on the page cannot
  read it.
- For larger services there are ready-made logins (OpenID Connect) and passkeys, which leave no password to steal.
