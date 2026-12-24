//! Example of the service block: seat bookings for a workshop.
//!
//! `cargo run -p service` sends a few requests inside the program.
//! `cargo run -p service -- serve` listens on `BOOKINGS__BIND_ADDR` (default `127.0.0.1:3000`).
//! `cargo run -p service -- healthcheck` asks the running service whether it is ready.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tower::ServiceExt;
use tower_http::timeout::TimeoutLayer;
use tracing_subscriber::EnvFilter;

/// The settings, read once at start.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    bind: SocketAddr,
    seats: usize,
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
            bind: setting(&lookup, "BOOKINGS__BIND_ADDR", localhost)?,
            seats: setting(&lookup, "BOOKINGS__SEATS", 30)?,
            timeout: Duration::from_secs(setting(&lookup, "BOOKINGS__TIMEOUT_SECONDS", 5)?),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
struct Booking {
    seat: usize,
    name: String,
}

/// The body of a request. An unknown field is refused, so a misspelled one is not lost silently.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewBooking {
    name: String,
}

/// What all requests share.
#[derive(Debug)]
struct App {
    /// Seat number to the name of the person who booked it.
    booked: Mutex<BTreeMap<usize, String>>,
    seats: usize,
    ready: AtomicBool,
    requests: AtomicU64,
    failures: AtomicU64,
}

impl App {
    fn new(seats: usize) -> Self {
        Self {
            booked: Mutex::default(),
            seats,
            ready: AtomicBool::new(true),
            requests: AtomicU64::new(0),
            failures: AtomicU64::new(0),
        }
    }

    fn booked(&self) -> MutexGuard<'_, BTreeMap<usize, String>> {
        self.booked.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Errors answer with JSON and a status code.
fn problem(status: StatusCode, message: &str) -> Response {
    (status, Json(serde_json::json!({ "error": message }))).into_response()
}

async fn book_seat(State(app): State<Arc<App>>, Json(new): Json<NewBooking>) -> Response {
    let name = new.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return problem(StatusCode::UNPROCESSABLE_ENTITY, "name: 1 to 80 characters");
    }
    // The lock is released at the end of the function and never held across an await.
    let mut booked = app.booked();
    let Some(seat) = (1..=app.seats).find(|seat| !booked.contains_key(seat)) else {
        return problem(StatusCode::CONFLICT, "no free seat");
    };
    booked.insert(seat, name.to_owned());
    tracing::info!(seat, "seat booked");
    let booking = Booking {
        seat,
        name: name.to_owned(),
    };
    (StatusCode::CREATED, Json(booking)).into_response()
}

async fn cancel_booking(State(app): State<Arc<App>>, Path(seat): Path<usize>) -> Response {
    if app.booked().remove(&seat).is_some() {
        StatusCode::NO_CONTENT.into_response()
    } else {
        problem(StatusCode::NOT_FOUND, "this seat is not booked")
    }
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
        .route("/bookings", post(book_seat))
        .route("/bookings/{seat}", delete(cancel_booking))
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

/// Ask `/readyz` of the service that listens on `bind`. The container runs this as its health
/// check, so the image needs no `curl` and no shell.
async fn healthy(mut address: SocketAddr) -> bool {
    // `0.0.0.0` means "listen everywhere"; to connect, use the loopback address.
    if address.ip().is_unspecified() {
        address.set_ip(match address {
            SocketAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            SocketAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    let ask = async {
        let mut stream = TcpStream::connect(address).await?;
        stream
            .write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        // The status line starts with these 12 bytes; nothing else is needed.
        let mut start = [0; 12];
        stream.read_exact(&mut start).await?;
        std::io::Result::Ok(start)
    };
    let answer = tokio::time::timeout(Duration::from_secs(2), ask).await;
    matches!(answer, Ok(Ok(start)) if &start == b"HTTP/1.1 200")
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
    let app = Arc::new(App::new(config.seats));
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
    match std::env::args().nth(1).as_deref() {
        Some("serve") => serve(config).await?,
        Some("healthcheck") => {
            if !healthy(config.bind).await {
                return Err("the service is not ready".into());
            }
        }
        _ => {
            let router = router(Arc::new(App::new(config.seats)), config.timeout);
            for (method, uri, body) in [
                ("POST", "/bookings", r#"{"name":"Ada"}"#),
                ("DELETE", "/bookings/1", ""),
                ("GET", "/metrics", ""),
            ] {
                let (status, text) = call(&router, method, uri, body).await?;
                println!("{method} {uri} -> {status} {}", text.trim_end());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{App, Config, ConfigError, TimeoutLayer, call, healthy, router};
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
        assert_eq!(config.seats, 30);
        let error = Config::from_lookup(|name| (name == "BOOKINGS__SEATS").then(|| "many".into()));
        assert_eq!(
            error,
            Err(ConfigError {
                name: "BOOKINGS__SEATS",
                value: String::from("many")
            })
        );
    }

    #[tokio::test]
    async fn seats_are_booked_until_none_is_free_and_a_cancelled_one_returns() {
        let (_, router) = app();
        for name in ["Ada", "Grace"] {
            let body = format!(r#"{{"name":"{name}"}}"#);
            let (status, _) = call(&router, "POST", "/bookings", &body).await.unwrap();
            assert_eq!(status, StatusCode::CREATED);
        }
        let third = r#"{"name":"Alan"}"#;
        let full = call(&router, "POST", "/bookings", third).await.unwrap();
        assert_eq!(full.0, StatusCode::CONFLICT);
        let cancelled = call(&router, "DELETE", "/bookings/1", "").await.unwrap();
        assert_eq!(cancelled.0, StatusCode::NO_CONTENT);
        let again = call(&router, "DELETE", "/bookings/1", "").await.unwrap();
        assert_eq!(again.0, StatusCode::NOT_FOUND);
        let (_, booking) = call(&router, "POST", "/bookings", third).await.unwrap();
        assert!(booking.contains(r#""seat":1"#), "{booking}");
    }

    #[tokio::test]
    async fn input_is_limited() {
        let (_, router) = app();
        let blank = call(&router, "POST", "/bookings", r#"{"name":" "}"#).await;
        assert_eq!(blank.unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);
        let misspelled = r#"{"name":"Ada","nmae":"Grace"}"#;
        let unknown = call(&router, "POST", "/bookings", misspelled).await;
        assert_eq!(unknown.unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);
        let huge = format!(r#"{{"name":"{}"}}"#, "x".repeat(10_000));
        let (status, _) = call(&router, "POST", "/bookings", &huge).await.unwrap();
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

    #[tokio::test]
    async fn the_health_check_follows_readiness() {
        let (app, router) = app();
        // Port 0: the system picks a free one.
        let listener = tokio::net::TcpListener::bind("0.0.0.0:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, router).await });
        assert!(healthy(address).await);
        app.ready.store(false, Ordering::Relaxed);
        assert!(!healthy(address).await);
        server.abort();
        assert!(server.await.unwrap_err().is_cancelled());
        assert!(!healthy(address).await);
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
