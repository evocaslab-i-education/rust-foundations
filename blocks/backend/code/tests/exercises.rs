//! Tests of the exercises. They are ignored until you solve them: `cargo test -p backend -- --ignored`.
//!
//! The handlers are tested through the router, without a network port.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use backend::{
    ApiError, MAX_CHARS, Note, clean_text, find_note, import_notes, insert_note, memory_pool,
    router,
};
use tower::ServiceExt;

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn post(body: &str) -> Request<Body> {
    Request::post("/notes")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}

#[test]
#[ignore = "exercise"]
fn exercise_1_status() {
    assert_eq!(ApiError::NotFound.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        ApiError::BadLength.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        ApiError::Database(sqlx::Error::PoolClosed).status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_2_clean_text() {
    assert_eq!(clean_text("  hi  ").unwrap(), "hi");
    let longest = "ї".repeat(MAX_CHARS);
    assert_eq!(clean_text(&longest).unwrap(), longest);
    assert!(matches!(clean_text("   "), Err(ApiError::BadLength)));
    let too_long = "a".repeat(MAX_CHARS + 1);
    assert!(matches!(clean_text(&too_long), Err(ApiError::BadLength)));
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_3_insert_note() {
    let pool = memory_pool().await.unwrap();
    let first = insert_note(&pool, "one").await.unwrap();
    let second = insert_note(&pool, "it's'); DROP TABLE notes; --")
        .await
        .unwrap();
    assert_eq!(first.text, "one");
    assert_eq!(second.text, "it's'); DROP TABLE notes; --");
    assert!(second.id > first.id);
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_4_find_note() {
    let pool = memory_pool().await.unwrap();
    sqlx::query("INSERT INTO notes (id, text) VALUES (5, 'five')")
        .execute(&pool)
        .await
        .unwrap();
    let five = Note {
        id: 5,
        text: String::from("five"),
    };
    assert_eq!(find_note(&pool, 5).await.unwrap(), Some(five));
    assert_eq!(find_note(&pool, 6).await.unwrap(), None);
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_5_create_note() {
    let app = router(memory_pool().await.unwrap());
    let (status, text) = send(&app, post(r#"{"text":" hello "}"#)).await;
    assert_eq!(status, StatusCode::CREATED);
    let note: Note = serde_json::from_str(&text).unwrap();
    assert_eq!(note.text, "hello");
    let (status, _) = send(&app, post(r#"{"text":""}"#)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = send(&app, post(r#"{"text":"a","txet":"b"}"#)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "unknown field");
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_6_get_note() {
    let pool = memory_pool().await.unwrap();
    sqlx::query("INSERT INTO notes (id, text) VALUES (1, 'first')")
        .execute(&pool)
        .await
        .unwrap();
    let app = router(pool);
    let (status, text) = send(&app, get("/notes/1")).await;
    assert_eq!(status, StatusCode::OK);
    let note: Note = serde_json::from_str(&text).unwrap();
    assert_eq!(note.text, "first");
    let (status, _) = send(&app, get("/notes/2")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

async fn texts(pool: &sqlx::SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT text FROM notes ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_7_import_notes() {
    let pool = memory_pool().await.unwrap();
    assert_eq!(import_notes(&pool, &[" a ", "b"]).await.unwrap(), 2);
    assert_eq!(texts(&pool).await, ["a", "b"]);
    let bad = import_notes(&pool, &["c", "  ", "d"]).await;
    assert!(matches!(bad, Err(ApiError::BadLength)));
    assert_eq!(
        texts(&pool).await,
        ["a", "b"],
        "nothing of a bad list stays"
    );

    // Now the database itself refuses the second text.
    sqlx::query("CREATE UNIQUE INDEX one_of_each ON notes (text)")
        .execute(&pool)
        .await
        .unwrap();
    let twice = import_notes(&pool, &["e", "a"]).await;
    assert!(matches!(twice, Err(ApiError::Database(_))));
    assert_eq!(texts(&pool).await, ["a", "b"], "the first one is undone");
    assert_eq!(import_notes(&pool, &[]).await.unwrap(), 0);
}
