//! Tests of the exercises. They are ignored until you solve them: `cargo test -p web-first -- --ignored`.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use tokio::sync::Mutex;
use tower::ServiceExt;
use web_first::{Board, Score, ScoreError, add_points, app, refusal};

fn score(team: &str, points: u32) -> Score {
    Score {
        team: String::from(team),
        points,
    }
}

/// Send one request to the board; the status code and the body.
async fn send(board: &Board, method: &str, body: &'static str) -> Option<(u16, String)> {
    let request = Request::builder()
        .method(method)
        .uri("/scores")
        .header("content-type", "application/json")
        .body(Body::from(body))
        .ok()?;
    let response = app(Arc::clone(board)).oneshot(request).await.ok()?;
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), 10_000).await.ok()?;
    Some((status, String::from_utf8_lossy(&bytes).into_owned()))
}

#[test]
#[ignore = "exercise"]
fn exercise_1_add_points() {
    let mut board = Vec::new();
    assert_eq!(add_points(&mut board, "owls", 3), Ok(3));
    assert_eq!(add_points(&mut board, "  cats ", 5), Ok(5));
    assert_eq!(add_points(&mut board, "owls", 10), Ok(13));
    assert_eq!(add_points(&mut board, "  ", 11), Err(ScoreError::NoName));
    assert_eq!(
        add_points(&mut board, "bats", 11),
        Err(ScoreError::TooMany(11))
    );
    assert_eq!(board, vec![score("owls", 13), score("cats", 5)]);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_reply() {
    assert_eq!(
        refusal(&ScoreError::NoName),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            String::from("the team has no name")
        )
    );
    assert_eq!(
        refusal(&ScoreError::TooMany(12)),
        (
            StatusCode::BAD_REQUEST,
            String::from("12 points at once is more than 10")
        )
    );
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_3_list_scores() {
    let board: Board = Arc::new(Mutex::new(vec![score("owls", 3), score("cats", 5)]));
    assert_eq!(
        send(&board, "GET", "").await,
        Some((
            200,
            String::from(r#"[{"team":"owls","points":3},{"team":"cats","points":5}]"#)
        ))
    );
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_4_post_points() {
    let board: Board = Arc::default();
    assert_eq!(
        send(&board, "POST", r#"{"team":" owls ","points":4}"#).await,
        Some((201, String::from(r#"{"team":"owls","points":4}"#)))
    );
    assert_eq!(
        send(&board, "POST", r#"{"team":"owls","points":3}"#).await,
        Some((201, String::from(r#"{"team":"owls","points":7}"#)))
    );
    assert_eq!(
        send(&board, "POST", r#"{"team":"owls","points":40}"#).await,
        Some((400, String::from("40 points at once is more than 10")))
    );
    assert_eq!(board.lock().await.len(), 1);
}
