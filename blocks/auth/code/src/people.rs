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
