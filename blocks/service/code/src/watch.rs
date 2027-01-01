//! What the service tells about itself: a log line for each request, its health and its numbers.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::App;

/// Numbers that only grow. Many requests may add to them at the same time.
#[derive(Default)]
pub struct Counts {
    requests: AtomicU64,
    failures: AtomicU64,
}

/// Runs around every request. The query and the body may hold secrets, so they are not logged.
pub async fn observe(State(app): State<App>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let start = Instant::now();
    let response = next.run(request).await;
    let status = response.status();
    app.counts.requests.fetch_add(1, Ordering::Relaxed);
    if status.is_server_error() {
        app.counts.failures.fetch_add(1, Ordering::Relaxed);
    }
    let millis = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    tracing::info!(%method, path, status = status.as_u16(), millis, "request");
    response
}

/// Is the process alive? If not, it is restarted. So nothing else is asked here.
pub async fn live() -> &'static str {
    "alive\n"
}

/// May new requests come here? Not without the database, and not while we stop.
pub async fn ready(State(app): State<App>) -> (StatusCode, &'static str) {
    if app.stopping.is_cancelled() {
        return (StatusCode::SERVICE_UNAVAILABLE, "stopping\n");
    }
    match sqlx::query("SELECT 1").execute(&app.pool).await {
        Ok(_) => (StatusCode::OK, "ready\n"),
        Err(error) => {
            tracing::error!(%error, "the database does not answer");
            (StatusCode::SERVICE_UNAVAILABLE, "no database\n")
        }
    }
}

/// The numbers in the text format of Prometheus, a common program for this.
pub async fn metrics(State(app): State<App>) -> String {
    format!(
        "# TYPE http_requests_total counter\nhttp_requests_total {}\n\
         # TYPE http_failures_total counter\nhttp_failures_total {}\n",
        app.counts.requests.load(Ordering::Relaxed),
        app.counts.failures.load(Ordering::Relaxed),
    )
}

/// Ask the service at `address` whether it is ready. This is a second run of the same program, so a
/// machine without `curl` can check it too.
pub async fn is_ready(mut address: SocketAddr) -> bool {
    // `0.0.0.0` and `::` mean "listen everywhere". One cannot call there, but one can call oneself.
    if address.ip().is_unspecified() {
        address.set_ip(match address.ip() {
            IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    let ask = async {
        let mut stream = TcpStream::connect(address).await?;
        stream
            .write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        // The answer begins with these 12 bytes. We do not need more.
        let mut start = [0; 12];
        stream.read_exact(&mut start).await?;
        Ok::<_, std::io::Error>(start)
    };
    let answer = tokio::time::timeout(Duration::from_secs(2), ask).await;
    matches!(answer, Ok(Ok(start)) if &start == b"HTTP/1.1 200")
}
