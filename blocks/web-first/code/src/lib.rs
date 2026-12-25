//! Exercises of the web-first block: a score board of a quiz. Replace each `todo!()` with your code.
//!
//! Check your work with `cargo test -p web-first -- --ignored`.
#![allow(
    unused_variables,
    reason = "a `todo!()` body does not read its arguments"
)]

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

/// The points of one team.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Score {
    /// The name of the team.
    pub team: String,
    /// All its points so far.
    pub points: u32,
}

/// The body of `POST /scores`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewPoints {
    /// The name of the team.
    pub team: String,
    /// The points to add.
    pub points: u32,
}

/// Why points are not added.
#[derive(Debug, PartialEq, Eq)]
pub enum ScoreError {
    /// The name of the team is empty or only spaces.
    NoName,
    /// More than 10 points at once; carries the number that was sent.
    TooMany(u32),
}

/// What every request can reach: the board, one user at a time.
pub type Board = Arc<Mutex<Vec<Score>>>;

/// Exercise 1. Add `points` to `team`, which is added at the end of the board when it is new.
/// Spaces around the name do not count. Return the new total of the team. On an error the board
/// does not change.
///
/// # Errors
///
/// [`ScoreError::NoName`] for an empty name (checked first), [`ScoreError::TooMany`] for more than
/// 10 points.
#[allow(
    clippy::ptr_arg,
    reason = "the solution adds a team to the list; a `todo!()` body hides that from the lint"
)]
pub fn add_points(board: &mut Vec<Score>, team: &str, points: u32) -> Result<u32, ScoreError> {
    todo!()
}

/// Exercise 2. The status code and the message for an error: 422 with `the team has no name`,
/// and 400 with `<number> points at once is more than 10`.
#[must_use]
pub fn refusal(error: &ScoreError) -> (StatusCode, String) {
    todo!()
}

/// Exercise 3. `GET /scores`: the whole board as JSON, in its order.
pub async fn list_scores(State(board): State<Board>) -> Json<Vec<Score>> {
    todo!()
}

/// Exercise 4. `POST /scores`: add the points and answer 201 with the team's [`Score`]
/// (the name without the spaces around it).
///
/// # Errors
///
/// The reply of [`refusal`] when the points are not added.
pub async fn post_points(
    State(board): State<Board>,
    Json(input): Json<NewPoints>,
) -> Result<(StatusCode, Json<Score>), (StatusCode, String)> {
    todo!()
}

/// Exercise 5. `GET /leader`: the team with the most points, as JSON. When several teams have
/// the most points, the one that stands first on the board wins.
///
/// # Errors
///
/// 404 with `no teams yet` when the board is empty.
pub async fn get_leader(State(board): State<Board>) -> Result<Json<Score>, (StatusCode, String)> {
    todo!()
}

/// The routes of the score board (ready: nothing to do here).
pub fn app(board: Board) -> Router {
    Router::new()
        .route("/scores", get(list_scores).post(post_points))
        .route("/leader", get(get_leader))
        .with_state(board)
}
