//! Example of the service block: a ticket queue for a help desk.
//!
//! `cargo run -p service` sends a few requests inside the program.
//! `cargo run -p service -- serve` listens on `BIND_ADDR` (default `127.0.0.1:3000`).

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;
use tower_http::timeout::TimeoutLayer;
use tracing_subscriber::EnvFilter;

/// The settings, read once at start.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    bind: SocketAddr,
    max_queue: usize,
    timeout: Duration,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{name} has an invalid value: {value:?}")]
struct ConfigError {
    name: &'static str,
    value: String,
}

/// Parse the variable `name`, or take `default` when it is not set.
fn setting<T: std::str::FromStr>(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &'static str,
    default: T,
) -> Result<T, ConfigError> {
    match lookup(name) {
        None => Ok(default),
        Some(value) => value.parse().map_err(|_| ConfigError { name, value }),
    }
}

impl Config {
    /// `lookup` is `std::env::var` in the program and a plain closure in the tests.
    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let localhost = SocketAddr::from(([127, 0, 0, 1], 3000));
        Ok(Self {
            bind: setting(&lookup, "BIND_ADDR", localhost)?,
            max_queue: setting(&lookup, "MAX_QUEUE", 100)?,
            timeout: Duration::from_millis(setting(&lookup, "TIMEOUT_MS", 2_000)?),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
struct Ticket {
    number: u64,
    topic: String,
}

#[derive(Debug, Deserialize)]
struct NewTicket {
    topic: String,
}

/// What all requests share.
#[derive(Debug)]
struct App {
    queue: Mutex<VecDeque<Ticket>>,
    max_queue: usize,
    issued: AtomicU64,
    ready: AtomicBool,
    requests: AtomicU64,
    failures: AtomicU64,
}

impl App {
    fn new(max_queue: usize) -> Self {
        Self {
            queue: Mutex::default(),
            max_queue,
            issued: AtomicU64::new(0),
            ready: AtomicBool::new(true),
            requests: AtomicU64::new(0),
            failures: AtomicU64::new(0),
        }
    }
}

/// Errors answer with JSON and a status code.
fn problem(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({ "error": message }))).into_response()
}

async fn create_ticket(State(app): State<Arc<App>>, Json(new): Json<NewTicket>) -> Response {
    let topic = new.topic.trim();
    if topic.is_empty() || topic.chars().count() > 80 {
        return problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "topic: 1 to 80 characters",
        );
    }
    // The lock is released at the end of the block, never held across an await.
    let mut queue = app.queue.lock().unwrap_or_else(PoisonError::into_inner);
    if queue.len() >= app.max_queue {
        return problem(StatusCode::SERVICE_UNAVAILABLE, "the queue is full");
    }
    let ticket = Ticket {
        number: app.issued.fetch_add(1, Ordering::Relaxed) + 1,
        topic: topic.to_owned(),
    };
    queue.push_back(ticket.clone());
    tracing::info!(number = ticket.number, "ticket issued");
    (StatusCode::CREATED, Json(ticket)).into_response()
}

async fn next_ticket(State(app): State<Arc<App>>) -> Response {
    let ticket = app
        .queue
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pop_front();
    ticket.map_or_else(
        || StatusCode::NO_CONTENT.into_response(),
        |ticket| Json(ticket).into_response(),
    )
}

/// Liveness: the process answers. A failing liveness check means "restart me".
async fn live() -> &'static str {
    "ok"
}

/// Readiness: may new traffic come? False while shutting down.
async fn ready(State(app): State<Arc<App>>) -> Response {
    if app.ready.load(Ordering::Relaxed) {
        "ready".into_response()
    } else {
        problem(StatusCode::SERVICE_UNAVAILABLE, "shutting down")
    }
}

/// Counters in the Prometheus text format.
async fn metrics(State(app): State<Arc<App>>) -> String {
    format!(
        "# TYPE http_requests_total counter\nhttp_requests_total {}\n\
         # TYPE http_server_errors_total counter\nhttp_server_errors_total {}\n",
        app.requests.load(Ordering::Relaxed),
        app.failures.load(Ordering::Relaxed),
    )
}

/// Middleware: log and count every request. The body and the query are not logged.
async fn observe(State(app): State<Arc<App>>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    let status = response.status();
    app.requests.fetch_add(1, Ordering::Relaxed);
    if status.is_server_error() {
        app.failures.fetch_add(1, Ordering::Relaxed);
    }
    tracing::info!(%method, path, status = status.as_u16(), "request");
    response
}

/// The routes with their limits: a small body, a time limit, then logging around both.
fn router(app: Arc<App>, timeout: Duration) -> Router {
    Router::new()
        .route("/tickets", post(create_ticket))
        .route("/tickets/next", post(next_ticket))
        .route("/healthz", get(live))
        .route("/readyz", get(ready))
        .route("/metrics", get(metrics))
        .layer(DefaultBodyLimit::max(4 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            timeout,
        ))
        .layer(middleware::from_fn_with_state(Arc::clone(&app), observe))
        .with_state(app)
}

/// Wait for Ctrl+C or, on Unix, the `SIGTERM` that `docker stop` sends.
async fn stop_signal() {
    let ctrl_c = async {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}

async fn serve(config: Config) -> std::io::Result<()> {
    let app = Arc::new(App::new(config.max_queue));
    let listener = tokio::net::TcpListener::bind(config.bind).await?;
    tracing::info!(address = %listener.local_addr()?, "listening");
    let draining = Arc::clone(&app);
    axum::serve(listener, router(app, config.timeout))
        .with_graceful_shutdown(async move {
            stop_signal().await;
            draining.ready.store(false, Ordering::Relaxed);
            tracing::info!("shutting down: finishing open requests");
        })
        .await
}

/// Send one request to the router and read the whole answer.
async fn call(
    router: &Router,
    method: &str,
    uri: &str,
    body: &str,
) -> Result<(StatusCode, String), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))?;
    let response = router.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 64 * 1024).await?;
    Ok((status, String::from_utf8(bytes.to_vec())?))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let config = Config::from_lookup(|name| std::env::var(name).ok())?;
    if std::env::args().nth(1).as_deref() == Some("serve") {
        serve(config).await?;
        return Ok(());
    }
    let router = router(Arc::new(App::new(config.max_queue)), config.timeout);
    for (method, uri, body) in [
        ("POST", "/tickets", r#"{"topic":"printer"}"#),
        ("POST", "/tickets/next", ""),
        ("GET", "/metrics", ""),
    ] {
        let (status, text) = call(&router, method, uri, body).await?;
        println!("{method} {uri} -> {status} {}", text.trim_end());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{App, Config, ConfigError, TimeoutLayer, call, router};
    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::get;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    fn app() -> (Arc<App>, Router) {
        let app = Arc::new(App::new(2));
        (Arc::clone(&app), router(app, Duration::from_secs(1)))
    }

    #[test]
    fn config_takes_defaults_and_names_bad_values() {
        let config = Config::from_lookup(|_| None).unwrap();
        assert_eq!(config.bind.port(), 3000);
        assert_eq!(config.max_queue, 100);
        let error = Config::from_lookup(|name| (name == "MAX_QUEUE").then(|| "many".into()));
        assert_eq!(
            error,
            Err(ConfigError {
                name: "MAX_QUEUE",
                value: String::from("many")
            })
        );
    }

    #[tokio::test]
    async fn tickets_come_out_in_order_until_the_queue_is_empty() {
        let (_, router) = app();
        for topic in ["a", "b"] {
            let body = format!(r#"{{"topic":"{topic}"}}"#);
            let (status, _) = call(&router, "POST", "/tickets", &body).await.unwrap();
            assert_eq!(status, StatusCode::CREATED);
        }
        let full = call(&router, "POST", "/tickets", r#"{"topic":"c"}"#).await;
        assert_eq!(full.unwrap().0, StatusCode::SERVICE_UNAVAILABLE);
        let (_, first) = call(&router, "POST", "/tickets/next", "").await.unwrap();
        assert!(first.contains(r#""topic":"a""#), "{first}");
        call(&router, "POST", "/tickets/next", "").await.unwrap();
        let empty = call(&router, "POST", "/tickets/next", "").await.unwrap();
        assert_eq!(empty.0, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn input_is_limited() {
        let (_, router) = app();
        let blank = call(&router, "POST", "/tickets", r#"{"topic":" "}"#).await;
        assert_eq!(blank.unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);
        let huge = format!(r#"{{"topic":"{}"}}"#, "x".repeat(10_000));
        let (status, _) = call(&router, "POST", "/tickets", &huge).await.unwrap();
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn health_readiness_and_metrics() {
        let (app, router) = app();
        assert_eq!(
            call(&router, "GET", "/readyz", "").await.unwrap().0,
            StatusCode::OK
        );
        app.ready.store(false, Ordering::Relaxed);
        assert_eq!(
            call(&router, "GET", "/readyz", "").await.unwrap().0,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            call(&router, "GET", "/healthz", "").await.unwrap().0,
            StatusCode::OK
        );
        let (_, text) = call(&router, "GET", "/metrics", "").await.unwrap();
        assert!(text.contains("http_requests_total 3"), "{text}");
        assert!(text.contains("http_server_errors_total 1"), "{text}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_slow_request_is_cut_off() {
        let slow = Router::new()
            .route("/slow", get(|| tokio::time::sleep(Duration::from_secs(60))))
            .layer(TimeoutLayer::with_status_code(
                StatusCode::SERVICE_UNAVAILABLE,
                Duration::from_secs(1),
            ));
        let (status, _) = call(&slow, "GET", "/slow", "").await.unwrap();
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }
}
