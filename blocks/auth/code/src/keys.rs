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
