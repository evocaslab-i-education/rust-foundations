//! One shape for every error of a service.
//!
//! Run it with `cargo run -p real-users --example errors`.

use std::collections::BTreeMap;

use axum::body::{Body, to_bytes};
use axum::extract::Path;
use axum::http::{HeaderMap, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use tower::ServiceExt;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};

/// The body of every failed request.
#[derive(Serialize)]
struct ErrorBody {
    /// A fixed word that a program can compare. It never changes once published.
    code: &'static str,
    /// A sentence for a person. It may be reworded at any time.
    detail: String,
    /// What is wrong with which part of the input, when that is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<BTreeMap<&'static str, String>>,
    /// The id that is also in the log.
    request_id: String,
}

enum ApiError {
    NotANumber(String),
    NotFound,
    Internal(&'static str),
}

/// The one place where an error becomes an answer.
fn answer(error: ApiError, headers: &HeaderMap) -> Response {
    let request_id = headers
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let (status, code, detail, fields) = match error {
        ApiError::NotANumber(text) => {
            let fields = BTreeMap::from([("id", format!("`{text}` is not a number"))]);
            let detail = "the request is not valid".to_string();
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid",
                detail,
                Some(fields),
            )
        }
        ApiError::NotFound => {
            let detail = "there is no such reading".to_string();
            (StatusCode::NOT_FOUND, "not_found", detail, None)
        }
        ApiError::Internal(cause) => {
            // The cause is for the log. The client gets the id to ask about it.
            eprintln!("request {request_id}: {cause}");
            let detail = "the server failed".to_string();
            (StatusCode::INTERNAL_SERVER_ERROR, "internal", detail, None)
        }
    };
    let body = ErrorBody {
        code,
        detail,
        fields,
        request_id,
    };
    (status, Json(body)).into_response()
}

/// Reading 1 exists, reading 0 is broken, there are no others.
async fn reading(Path(id): Path<String>, headers: HeaderMap) -> Response {
    match id.parse::<u32>() {
        Ok(1) => "1200".into_response(),
        Ok(0) => answer(ApiError::Internal("the disk is gone"), &headers),
        Ok(_) => answer(ApiError::NotFound, &headers),
        Err(_) => answer(ApiError::NotANumber(id), &headers),
    }
}

fn app() -> Router {
    Router::new()
        .route("/readings/{id}", get(reading))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
}

/// The status and the body that a request with the id `abc` gets.
async fn ask(path: &str) -> (u16, String) {
    let request = Request::builder()
        .uri(path)
        .header("x-request-id", "abc")
        .body(Body::empty())
        .expect("a valid request");
    let response = app().oneshot(request).await.expect("a router cannot fail");
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), 4096).await.expect("a body");
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::main]
async fn main() {
    for path in ["/readings/x", "/readings/2", "/readings/0"] {
        let (status, body) = ask(path).await;
        println!("{status} {body}");
    }
}

#[cfg(test)]
mod tests {
    use super::ask;

    #[tokio::test]
    async fn every_failure_has_the_same_shape() {
        let cases = [
            (
                "/readings/x",
                422,
                r#"{"code":"invalid","detail":"the request is not valid","fields":{"id":"`x` is not a number"},"request_id":"abc"}"#,
            ),
            (
                "/readings/2",
                404,
                r#"{"code":"not_found","detail":"there is no such reading","request_id":"abc"}"#,
            ),
            (
                "/readings/0",
                500,
                r#"{"code":"internal","detail":"the server failed","request_id":"abc"}"#,
            ),
        ];
        for (path, status, body) in cases {
            assert_eq!(ask(path).await, (status, body.to_string()), "{path}");
        }
    }
}
