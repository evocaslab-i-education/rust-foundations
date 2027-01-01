//! Meterbook as a service: settings, logs, health, limits and a clean stop.
//!
//! Run it with `cargo run -p service -- import <file> | serve | healthcheck`.

mod settings;
mod store;
mod watch;

use std::env;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use service::meterbook::day::Day;
use service::meterbook::{Kind, Reading, describe, exit_code, load, report};
use sqlx::SqlitePool;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower_http::timeout::TimeoutLayer;
use tracing_subscriber::EnvFilter;

use settings::Settings;
use store::{StoreError, Stored};
use watch::Counts;

/// What all requests share. A clone is cheap and means the same things.
#[derive(Clone)]
struct App {
    pool: SqlitePool,
    /// Set when the service has to stop.
    stopping: CancellationToken,
    counts: Arc<Counts>,
}

/// A reading as JSON.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadingJson {
    day: String,
    value: u32,
    #[serde(default)]
    new: bool,
}

impl From<&Reading> for ReadingJson {
    fn from(reading: &Reading) -> Self {
        Self {
            day: reading.day.to_string(),
            value: reading.value,
            new: reading.kind == Kind::NewMeter,
        }
    }
}

/// Every way in which a request can fail.
enum ApiError {
    /// The JSON was read, but this is not a day.
    NotADay(String),
    Store(StoreError),
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        ApiError::Store(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotADay(day) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("`{day}` is not a day, write it as 2026-03-31"),
            ),
            ApiError::Store(StoreError::Refused(error)) => (StatusCode::CONFLICT, describe(&error)),
            // What exactly failed is for the log, not for the client.
            ApiError::Store(error) => {
                tracing::error!(%error, "a request failed");
                let message = "the server failed, see its log".to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, message)
            }
        };
        (status, message).into_response()
    }
}

async fn get_readings(State(app): State<App>) -> Result<Json<Vec<ReadingJson>>, ApiError> {
    let readings = store::all(&app.pool).await?;
    Ok(Json(readings.iter().map(ReadingJson::from).collect()))
}

async fn add_reading(
    State(app): State<App>,
    Json(input): Json<ReadingJson>,
) -> Result<(StatusCode, Json<ReadingJson>), ApiError> {
    let Some(day) = Day::parse(&input.day) else {
        return Err(ApiError::NotADay(input.day));
    };
    let kind = if input.new {
        Kind::NewMeter
    } else {
        Kind::Ordinary
    };
    let reading = Reading {
        day,
        value: input.value,
        kind,
    };
    let status = match store::put(&app.pool, &reading).await? {
        Stored::Added => StatusCode::CREATED,
        Stored::AlreadyThere => StatusCode::OK,
    };
    Ok((status, Json(ReadingJson::from(&reading))))
}

async fn get_report(State(app): State<App>) -> Result<String, ApiError> {
    let readings = store::all(&app.pool).await?;
    Ok(report(&readings).join("\n"))
}

/// All routes, with the limits around them and the log around everything.
fn app(state: App, timeout: Duration) -> Router {
    let routes = Router::new()
        .route("/readings", get(get_readings).post(add_reading))
        .route("/report", get(get_report))
        .route("/healthz", get(watch::live))
        .route("/readyz", get(watch::ready))
        .route("/metrics", get(watch::metrics));
    limits(routes, timeout)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            watch::observe,
        ))
        .with_state(state)
}

/// No request may be larger than 4 KiB or take longer than `timeout`.
fn limits<S: Clone + Send + Sync + 'static>(routes: Router<S>, timeout: Duration) -> Router<S> {
    routes
        .layer(DefaultBodyLimit::max(4 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            timeout,
        ))
}

/// What to tell the user, and the exit code.
type Stop = (String, u8);

fn stop(error: &StoreError) -> Stop {
    let code = match error {
        StoreError::Refused(error) => exit_code(error),
        StoreError::Database(_) | StoreError::Damaged(_) => 1,
    };
    (error.to_string(), code)
}

async fn import(settings: &Settings, file: &str) -> Result<(), StoreError> {
    let readings = load(file)?;
    let pool = store::open(&settings.database).await?;
    let added = store::import(&pool, &readings).await?;
    println!("{added} new, {} already there", readings.len() - added);
    Ok(())
}

/// Wait for Ctrl+C or for `SIGTERM`, with which a machine asks a program to end.
async fn stop_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}

/// Answer requests until `state.stopping`; then finish the open ones and close the database.
async fn run_until(
    listener: TcpListener,
    state: App,
    timeout: Duration,
) -> Result<(), std::io::Error> {
    let stopping = state.stopping.clone();
    let pool = state.pool.clone();
    axum::serve(listener, app(state, timeout))
        .with_graceful_shutdown(async move { stopping.cancelled().await })
        .await?;
    pool.close().await;
    Ok(())
}

async fn serve(settings: &Settings) -> Result<(), Stop> {
    let failed = |error| (format!("cannot serve: {error}"), 1);
    let pool = store::open(&settings.database)
        .await
        .map_err(|error| stop(&error))?;
    let state = App {
        pool,
        stopping: CancellationToken::new(),
        counts: Arc::new(Counts::default()),
    };
    let listener = TcpListener::bind(settings.address).await.map_err(failed)?;
    tracing::info!(address = %settings.address, "listening");

    let stopping = state.stopping.clone();
    tokio::spawn(async move {
        if let Err(error) = stop_signal().await {
            tracing::error!(%error, "cannot wait for a stop signal");
        }
        tracing::info!("stopping: finishing the open requests");
        stopping.cancel();
    });
    run_until(listener, state, settings.timeout)
        .await
        .map_err(failed)?;
    tracing::info!("stopped");
    Ok(())
}

async fn run(args: &[String]) -> Result<(), Stop> {
    let settings =
        Settings::read(|name| env::var(name).ok()).map_err(|error| (error.to_string(), 2))?;
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["import", file] => import(&settings, file).await.map_err(|error| stop(&error)),
        ["serve"] => serve(&settings).await,
        ["healthcheck"] if watch::is_ready(settings.address).await => Ok(()),
        ["healthcheck"] => Err(("the service is not ready".to_string(), 1)),
        _ => Err(("usage: import <file> | serve | healthcheck".to_string(), 2)),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err((message, code)) => {
            eprintln!("error: {message}");
            ExitCode::from(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv6Addr, SocketAddr};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use axum::routing::get;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio_util::sync::CancellationToken;
    use tower::ServiceExt;

    use super::store::open;
    use super::watch::{Counts, is_ready};
    use super::{App, app, limits, run_until};

    /// The app on a new database file, a different one for each test, deleted at its end.
    struct Fresh {
        file: PathBuf,
        app: App,
    }

    impl Drop for Fresh {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.file);
        }
    }

    async fn fresh(name: &str) -> Fresh {
        let file = std::env::temp_dir().join(format!("service-{}-{name}.db", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let pool = open(&file.to_string_lossy()).await.expect("a new database");
        let app = App {
            pool,
            stopping: CancellationToken::new(),
            counts: Arc::new(Counts::default()),
        };
        Fresh { file, app }
    }

    const LIMIT: Duration = Duration::from_secs(1);
    const READING: &str = r#"{"day":"2026-05-31","value":60}"#;

    async fn send(router: Router, method: &str, path: &str, body: Body) -> (u16, String) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .expect("a request");
        let response = router.oneshot(request).await.expect("an answer");
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), 10_000)
            .await
            .expect("a short body");
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    #[tokio::test]
    async fn a_large_body_is_refused() {
        let fresh = fresh("large").await;
        let router = app(fresh.app.clone(), LIMIT);
        let large = format!("{READING}{}", " ".repeat(5000));
        let answer = send(router.clone(), "POST", "/readings", large.into()).await;
        assert_eq!(answer.0, 413);
        let answer = send(router, "POST", "/readings", READING.into()).await;
        assert_eq!(answer.0, 201);
    }

    #[tokio::test(start_paused = true)]
    async fn a_slow_handler_is_stopped() {
        let slow = Router::new().route(
            "/slow",
            get(|| tokio::time::sleep(Duration::from_secs(3600))),
        );
        let answer = send(limits(slow, LIMIT), "GET", "/slow", Body::empty()).await;
        assert_eq!(answer.0, 503);
    }

    #[tokio::test]
    async fn while_stopping_it_is_alive_but_not_ready() {
        let fresh = fresh("health").await;
        let router = app(fresh.app.clone(), LIMIT);
        let ask = |path: &'static str| send(router.clone(), "GET", path, Body::empty());
        assert_eq!(ask("/readyz").await.0, 200);
        fresh.app.stopping.cancel();
        assert_eq!(ask("/readyz").await.0, 503);
        assert_eq!(ask("/healthz").await.0, 200);
        let (_, numbers) = ask("/metrics").await;
        assert!(numbers.contains("http_requests_total 3\n"), "{numbers}");
        assert!(numbers.contains("http_failures_total 1\n"), "{numbers}");
    }

    #[tokio::test]
    async fn without_a_database_it_is_not_ready() {
        let fresh = fresh("closed").await;
        fresh.app.pool.close().await;
        let router = app(fresh.app.clone(), LIMIT);
        let answer = send(router, "GET", "/readyz", Body::empty()).await;
        assert_eq!(answer, (503, "no database\n".to_string()));
    }

    #[tokio::test]
    async fn a_database_failure_on_readings_returns_500_without_details() {
        let fresh = fresh("broken").await;
        sqlx::query("DROP TABLE readings")
            .execute(&fresh.app.pool)
            .await
            .expect("drop");
        let router = app(fresh.app.clone(), LIMIT);
        let answer = send(router.clone(), "GET", "/readings", Body::empty()).await;
        assert_eq!(answer, (500, "the server failed, see its log".to_string()));
        let (_, numbers) = send(router, "GET", "/metrics", Body::empty()).await;
        assert!(numbers.contains("http_failures_total 1\n"), "{numbers}");
    }

    #[tokio::test]
    async fn a_service_on_ipv6_everywhere_is_asked_on_ipv6() {
        let fresh = fresh("ipv6").await;
        // Only `::1`, as on a system where `[::]` does not answer IPv4 too.
        let listener = TcpListener::bind("[::1]:0").await.expect("a port");
        let port = listener.local_addr().expect("an address").port();
        let router = app(fresh.app.clone(), LIMIT);
        let server = tokio::spawn(async move { axum::serve(listener, router).await });
        assert!(is_ready(SocketAddr::from((Ipv6Addr::UNSPECIFIED, port))).await);
        server.abort();
    }

    #[tokio::test]
    async fn a_service_that_says_503_is_not_ready() {
        let fresh = fresh("unready").await;
        fresh.app.pool.close().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("an address");
        let router = app(fresh.app.clone(), LIMIT);
        let server = tokio::spawn(async move { axum::serve(listener, router).await });
        assert!(!is_ready(address).await);
        server.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn a_service_that_never_answers_is_not_ready() {
        // The system takes the connection, but nobody reads it.
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("an address");
        let answer = tokio::time::timeout(Duration::from_secs(10), is_ready(address)).await;
        assert_eq!(answer.ok(), Some(false), "it gives up by itself");
    }

    /// A real server: a request that has begun is finished, although the stop signal comes first.
    #[tokio::test]
    async fn an_open_request_is_finished_before_the_end() {
        let fresh = fresh("stop").await;
        // Port 0: the system picks a free one.
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("an address");
        let state = fresh.app.clone();
        let server = tokio::spawn(run_until(listener, state, Duration::from_secs(5)));
        assert!(is_ready(address).await);

        // Half a request, then the signal, then the other half.
        let (head, tail) = READING.split_at(10);
        let mut client = TcpStream::connect(address).await.expect("a connection");
        let start = format!(
            "POST /readings HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{head}",
            READING.len()
        );
        client.write_all(start.as_bytes()).await.expect("half");
        tokio::time::sleep(Duration::from_millis(100)).await;
        let stopped = Instant::now();
        fresh.app.stopping.cancel();
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(!is_ready(address).await, "no new connections");
        client.write_all(tail.as_bytes()).await.expect("the rest");
        let mut answer = String::new();
        client.read_to_string(&mut answer).await.expect("an answer");
        assert!(answer.starts_with("HTTP/1.1 201"), "{answer}");
        server.await.expect("no panic").expect("a clean end");
        assert!(stopped.elapsed() < Duration::from_secs(4));
    }

    #[tokio::test]
    async fn a_rule_breaking_reading_returns_409_and_is_not_a_failure() {
        let fresh = fresh("refused").await;
        let router = app(fresh.app.clone(), LIMIT);
        let answer = send(router.clone(), "POST", "/readings", READING.into()).await;
        assert_eq!(answer.0, 201);
        let smaller = r#"{"day":"2026-06-01","value":50}"#;
        let answer = send(router.clone(), "POST", "/readings", smaller.into()).await;
        assert_eq!(answer.0, 409);
        assert_eq!(answer.1, "not added: the last value is already 60");
        let (_, numbers) = send(router, "GET", "/metrics", Body::empty()).await;
        assert!(numbers.contains("http_requests_total 2\n"), "{numbers}");
        assert!(numbers.contains("http_failures_total 0\n"), "{numbers}");
    }
}
