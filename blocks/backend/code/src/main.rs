//! Example of the backend block: a small books API.
//!
//! `cargo run -p backend` sends a few requests to the router without any network port.
//! `cargo run -p backend -- serve` listens on <http://127.0.0.1:3000>.

use axum::body::{Body, to_bytes};
use axum::extract::{Path, State};
use axum::http::{Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use tower::ServiceExt;

#[derive(Debug, Serialize, sqlx::FromRow)]
struct Book {
    id: i64,
    title: String,
    author: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewBook {
    title: String,
    author: String,
}

/// Every way a request can fail, mapped to a status code in one place.
#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("no such book")]
    NotFound,
    #[error("title and author must not be empty")]
    Empty,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            Self::Empty => (StatusCode::UNPROCESSABLE_ENTITY, self.to_string()),
            // The details go to the log, not to the client.
            Self::Database(error) => {
                eprintln!("database error: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    String::from("internal error"),
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

async fn list_books(State(pool): State<SqlitePool>) -> Result<Json<Vec<Book>>, ApiError> {
    let books = sqlx::query_as("SELECT id, title, author FROM books ORDER BY id")
        .fetch_all(&pool)
        .await?;
    Ok(Json(books))
}

async fn create_book(
    State(pool): State<SqlitePool>,
    Json(new): Json<NewBook>,
) -> Result<(StatusCode, Json<Book>), ApiError> {
    let (title, author) = (new.title.trim(), new.author.trim());
    if title.is_empty() || author.is_empty() {
        return Err(ApiError::Empty);
    }
    // `?` placeholders keep the values apart from the SQL text: no SQL injection.
    let book = sqlx::query_as(
        "INSERT INTO books (title, author) VALUES (?, ?) RETURNING id, title, author",
    )
    .bind(title)
    .bind(author)
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, Json(book)))
}

async fn get_book(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Book>, ApiError> {
    sqlx::query_as("SELECT id, title, author FROM books WHERE id = ?")
        .bind(id)
        .fetch_optional(&pool)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/books", get(list_books).post(create_book))
        .route("/books/{id}", get(get_book))
        .with_state(pool)
}

/// A database in memory, with the migrations applied. It lives as long as its connection.
async fn memory_pool() -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect("sqlite::memory:")
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Send one request to the router and read the whole answer.
async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<&str>,
) -> Result<(StatusCode, String), Box<dyn std::error::Error>> {
    let mut request = Request::builder().method(method).uri(uri);
    if body.is_some() {
        request = request.header(header::CONTENT_TYPE, "application/json");
    }
    let request = request.body(body.map_or_else(Body::empty, |b| Body::from(b.to_owned())))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 64 * 1024).await?;
    Ok((status, String::from_utf8(bytes.to_vec())?))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = router(memory_pool().await?);
    if std::env::args().nth(1).as_deref() == Some("serve") {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
        println!("listening on http://{}", listener.local_addr()?);
        axum::serve(listener, app).await?;
        return Ok(());
    }
    let new = r#"{"title":"Notes on Ada","author":"A. Writer"}"#;
    for (method, uri, body) in [
        ("POST", "/books", Some(new)),
        ("GET", "/books", None),
        ("GET", "/books/99", None),
    ] {
        let (status, text) = call(&app, method, uri, body).await?;
        println!("{method} {uri} -> {status} {text}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{call, memory_pool, router};
    use axum::http::StatusCode;
    use serde_json::{Value, json};

    async fn app() -> axum::Router {
        router(memory_pool().await.unwrap())
    }

    fn value(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[tokio::test]
    async fn a_created_book_can_be_read() {
        let app = app().await;
        let body = r#"{"title":" Title ","author":"Someone"}"#;
        let (status, text) = call(&app, "POST", "/books", Some(body)).await.unwrap();
        assert_eq!(status, StatusCode::CREATED);
        let expected = json!({"id": 1, "title": "Title", "author": "Someone"});
        assert_eq!(value(&text), expected);
        let (status, text) = call(&app, "GET", "/books/1", None).await.unwrap();
        assert_eq!(status, StatusCode::OK);
        assert_eq!(value(&text), expected);
        let (_, list) = call(&app, "GET", "/books", None).await.unwrap();
        assert_eq!(value(&list), json!([expected]));
    }

    #[tokio::test]
    async fn errors_become_status_codes() {
        let app = app().await;
        let cases = [
            ("GET", "/books/7", None, StatusCode::NOT_FOUND),
            ("GET", "/books/seven", None, StatusCode::BAD_REQUEST),
            ("POST", "/books", Some("{"), StatusCode::BAD_REQUEST),
            (
                "POST",
                "/books",
                Some(r#"{"title":"x"}"#),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "POST",
                "/books",
                Some(r#"{"title":" ","author":"y"}"#),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "POST",
                "/books",
                Some(r#"{"title":"x","author":"y","auhtor":"z"}"#),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            ("DELETE", "/books", None, StatusCode::METHOD_NOT_ALLOWED),
        ];
        for (method, uri, body, expected) in cases {
            let (status, _) = call(&app, method, uri, body).await.unwrap();
            assert_eq!(status, expected, "{method} {uri} {body:?}");
        }
    }
}
