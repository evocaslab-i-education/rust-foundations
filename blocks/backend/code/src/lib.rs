//! Exercises of the backend block: a notes API. Replace each `todo!()` with your code.
//!
//! The table is in `migrations/0002_notes.sql`. Check your work with
//! `cargo test -p backend -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

pub mod meterbook;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

/// The longest note, in characters.
pub const MAX_CHARS: usize = 280;

/// A stored note.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Note {
    pub id: i64,
    pub text: String,
}

/// The body of a request that creates a note.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewNote {
    pub text: String,
}

/// Why a request failed.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("no such note")]
    NotFound,
    #[error("a note has 1 to {MAX_CHARS} characters")]
    BadLength,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl ApiError {
    /// Exercise 1. The status code of the error: 404 for a missing note, 422 for a bad length,
    /// 500 for a database error.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        todo!()
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        // Database details are not for the client.
        let message = match self {
            Self::Database(_) => String::from("internal error"),
            other => other.to_string(),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

/// A database in memory with all migrations applied. One connection that never closes: the data
/// lives as long as it does.
///
/// # Errors
///
/// Returns the error of the connection or of a migration.
pub async fn memory_pool() -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect("sqlite::memory:")
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Exercise 2. Trim the text and accept it when it has 1 to [`MAX_CHARS`] characters (characters,
/// not bytes).
///
/// # Errors
///
/// [`ApiError::BadLength`] otherwise.
pub fn clean_text(text: &str) -> Result<&str, ApiError> {
    todo!()
}

/// Exercise 3. Store a note and return it with its new id. Use a bound parameter (`?`).
///
/// # Errors
///
/// Returns the database error.
pub async fn insert_note(pool: &SqlitePool, text: &str) -> Result<Note, sqlx::Error> {
    todo!()
}

/// Exercise 4. The note with this id, or `None`.
///
/// # Errors
///
/// Returns the database error.
pub async fn find_note(pool: &SqlitePool, id: i64) -> Result<Option<Note>, sqlx::Error> {
    todo!()
}

/// Exercise 5. `POST /notes`: clean the text, store it and answer 201 with the note.
///
/// # Errors
///
/// [`ApiError::BadLength`] or [`ApiError::Database`].
pub async fn create_note(
    State(pool): State<SqlitePool>,
    Json(new): Json<NewNote>,
) -> Result<(StatusCode, Json<Note>), ApiError> {
    todo!()
}

/// Exercise 6. `GET /notes/{id}`: answer 200 with the note.
///
/// # Errors
///
/// [`ApiError::NotFound`] when there is none, or [`ApiError::Database`].
pub async fn get_note(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Note>, ApiError> {
    todo!()
}

/// Exercise 7. Store all `texts` or none of them, each cleaned as in exercise 2, and return how many
/// there were. One bad text, or an error of the database, leaves the table as it was.
///
/// # Errors
///
/// [`ApiError::BadLength`] or [`ApiError::Database`].
pub async fn import_notes(pool: &SqlitePool, texts: &[&str]) -> Result<usize, ApiError> {
    todo!()
}

/// The routes of the notes API (given).
pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/notes", post(create_note))
        .route("/notes/{id}", get(get_note))
        .with_state(pool)
}
