//! Ready-made tools for two of the four subjects: a secret that does not print, and one id per
//! request. Run with `cargo run -p real-users`.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response};
use axum::routing::get;
use secrecy::{ExposeSecret, SecretString};
use tower::ServiceExt;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};

/// The settings of a mail sender. `derive(Debug)` is safe here: `SecretString` hides itself.
#[derive(Debug)]
struct Mail {
    host: String,
    password: SecretString,
}

/// One line about the settings: a password is there, never what it is or how long.
fn summary(mail: &Mail) -> String {
    let state = if mail.password.expose_secret().is_empty() {
        "not set"
    } else {
        "set"
    };
    format!("{}: password {state}", mail.host)
}

/// A service that gives each request an id and returns it in the answer.
fn app() -> Router {
    Router::new()
        .route("/", get(|| async { "ok" }))
        // The last layer runs first: the id is set, then copied to the answer.
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
}

/// Send one request, with an id from the client when `id` is given.
async fn send(id: Option<&str>) -> Response<Body> {
    let mut request = Request::builder().uri("/");
    if let Some(id) = id {
        request = request.header("x-request-id", id);
    }
    let request = request.body(Body::empty()).expect("a valid request");
    app().oneshot(request).await.expect("a router cannot fail")
}

#[tokio::main]
async fn main() {
    let mail = Mail {
        host: "mail.example.org".to_owned(),
        password: SecretString::from("not-for-the-log"),
    };
    println!("settings: {mail:?}");
    println!("{}", summary(&mail));

    let made = send(None).await;
    println!("made by the service: {:?}", made.headers()["x-request-id"]);
    // This layer keeps any id the client sends. Exercise 2 is about what to accept.
    let kept = send(Some("anything-the-client-says")).await;
    println!(
        "taken from the client: {:?}",
        kept.headers()["x-request-id"]
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_does_not_print() {
        let mail = Mail {
            host: "mail.example.org".to_owned(),
            password: SecretString::from("not-for-the-log"),
        };
        let shown = format!("{mail:?}");
        assert!(shown.contains("mail.example.org"));
        assert!(!shown.contains("not-for-the-log"));
        assert_eq!(summary(&mail), "mail.example.org: password set");
    }

    #[tokio::test]
    async fn every_answer_has_an_id() {
        assert!(send(None).await.headers().contains_key("x-request-id"));
        assert_eq!(send(Some("abc")).await.headers()["x-request-id"], "abc");
    }
}
