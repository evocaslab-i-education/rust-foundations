# A service for real users

> **You need first:** [Backend](../backend/en.md), [Concurrency and async](../concurrency/en.md).

Your server works while you sit next to it. A *service* works while you sleep. Then nobody reads the terminal, somebody else
starts it, and one day it has to be stopped in the middle of a request.

**In short:** the program checks its settings at the start, writes a log line for every request, says whether it is healthy,
accepts nothing endless and stops without losing work.

**New here:** environment variables as settings, `tracing`, middleware, health checks, counters, limits, a clean stop.

## 1. Run it

```bash
mkdir -p target
export METERBOOK__DATABASE=target/service.db
cargo run -p service -- import blocks/service/code/data/readings.txt
cargo run -p service -- serve
```

`export` sets a variable for all programs that you start from this terminal. In PowerShell it is
`$env:METERBOOK__DATABASE = "target/service.db"`. In a second terminal:

```bash
curl http://127.0.0.1:3000/report
curl http://127.0.0.1:3000/readyz
curl http://127.0.0.1:3000/metrics
```

`/readyz` answers `ready`. Now look at the first terminal. For every request there is a line (shortened here):

```text
{"timestamp":"...","level":"INFO","fields":{"message":"request","method":"GET","path":"/report","status":200,"millis":0},...}
```

Stop the server with Ctrl+C. It says `stopping: finishing the open requests` and then `stopped`.

## 2. Predict

Two questions. Write your answers down first.

1. What happens if a setting is nonsense? `METERBOOK__TIMEOUT_SECONDS=soon cargo run -p service -- serve`
2. Somebody has sent half of a reading. Now you press Ctrl+C. Is the reading lost?

You can try the second one. Start the server again, type this in the second terminal, and press Ctrl+C in the first one within
three seconds:

```bash
(printf '{"day":"2026-05-31",'; sleep 3; printf '"value":60}') | curl -X POST -H 'content-type: application/json' -T - http://127.0.0.1:3000/readings
```

<details>
<summary>The answers</summary>

The first server does not start at all, and it names what is wrong:

```text
error: METERBOOK__TIMEOUT_SECONDS is `soon`, expected a number from 1 to 60
```

The second one waits for the other half, saves the reading, answers, and only then ends:

```text
{"day":"2026-05-31","value":60,"new":false}
```

If you call the server during these three seconds, there is no answer: it takes no new connections any more.

</details>

## 3. Build

Go on in the server of your `meterbook`.

```bash
cargo add tokio@1.54.2 --no-default-features --features io-util,macros,net,rt-multi-thread,signal,time
cargo add tokio-util@0.7.20 --no-default-features
cargo add tower-http@0.7.0 --no-default-features --features timeout
cargo add tracing@0.1.45
cargo add tracing-subscriber@0.3.24 --no-default-features --features env-filter,fmt,json,std
```

### Step 1: settings, checked at the start

Which address, which database, how long a request may take: that differs from machine to machine, so it does not belong in the
code. Services get such values in *environment variables*. A new file, `src/bin/server/settings.rs`:

```rust
//! The settings: read once, at the start, and checked there.

use std::fmt;
use std::net::SocketAddr;
use std::str::FromStr;
use std::time::Duration;

/// Everything that can be set from outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub address: SocketAddr,
    pub database: String,
    /// How long one request may take.
    pub timeout: Duration,
}

/// A variable whose value cannot be used.
#[derive(Debug, PartialEq)]
pub struct BadSetting {
    pub name: &'static str,
    pub value: String,
    pub expected: &'static str,
}

impl fmt::Display for BadSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let BadSetting {
            name,
            value,
            expected,
        } = self;
        write!(f, "{name} is `{value}`, expected {expected}")
    }
}

impl Settings {
    /// `lookup` finds the value of a variable: the environment in the program, a closure in a test.
    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Settings, BadSetting> {
        let address = value(
            &lookup,
            "METERBOOK__ADDRESS",
            SocketAddr::from(([127, 0, 0, 1], 3000)),
            "an address such as 127.0.0.1:3000",
        )?;
        let seconds = value(
            &lookup,
            "METERBOOK__TIMEOUT_SECONDS",
            5,
            "a number from 1 to 60",
        )?;
        if !(1..=60).contains(&seconds) {
            return Err(BadSetting {
                name: "METERBOOK__TIMEOUT_SECONDS",
                value: seconds.to_string(),
                expected: "a number from 1 to 60",
            });
        }
        Ok(Settings {
            address,
            database: lookup("METERBOOK__DATABASE").unwrap_or_else(|| "readings.db".to_string()),
            timeout: Duration::from_secs(seconds),
        })
    }
}

/// The value of one variable, or `default` if it is not set. A bad value is never replaced silently.
fn value<T: FromStr>(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &'static str,
    default: T,
    expected: &'static str,
) -> Result<T, BadSetting> {
    let Some(value) = lookup(name) else {
        return Ok(default);
    };
    value.parse().map_err(|_| BadSetting {
        name,
        value,
        expected,
    })
}
```

- **Missing and wrong are two cases.** For a missing variable there is a safe default. A wrong value stops the program. If it
  silently became the default, you would look for the mistake for hours.
- **Everything is read once.** A mistake shows at the start, while you are looking, and not at night.
- `read` does not ask the environment itself; it takes a function. A test gives it a closure. The environment belongs to all tests
  at the same time, so changing it there would disturb the others.
- The names begin with the name of the program. A bare `TIMEOUT` might already mean something to another one.

In `main.rs` (with `mod settings;` and `use settings::Settings;`), `run` reads the settings first, so the database is no longer an argument:

```rust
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
```

`import` and `serve` take `&settings`. A guard, `if watch::is_ready(..)`, may also wait with `.await`; you write this function in
step 3.

### Step 2: a log that a program can read

```rust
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
```

`tracing` replaces `println!` for everything the service tells about itself. Each entry has a level (`error`, `warn`, `info`, `debug`,
`trace`) and *fields*, and `.json()` writes one JSON object per line. So one can ask "all requests with status 500 since nine
o'clock". The level comes from the variable `RUST_LOG`; without it `info` counts.

In `ApiError` the `eprintln!` becomes:

```rust
                tracing::error!(%error, "a request failed");
```

`%error` is a field with the name `error`, written with `Display`; `?error` would use `Debug`.

All requests now share more than the pool. In `main.rs`:

```rust
/// What all requests share. A clone is cheap and means the same things.
#[derive(Clone)]
struct App {
    pool: SqlitePool,
    /// Set when the service has to stop.
    stopping: CancellationToken,
    counts: Arc<Counts>,
}
```

In the handlers `State(pool): State<SqlitePool>` becomes `State(app): State<App>`, and `&pool` becomes `&app.pool`. (If your server
already checks keys, its two `impl FromRequestParts<SqlitePool>` become `impl FromRequestParts<App>` in the same way.)

Every handler could write its own log line, and one day somebody would forget it. A *middleware* runs around all of them. The file
`watch.rs` begins with it (add `mod watch;` in `main.rs`):

```rust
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
```

`next.run(request).await` calls the rest: the handler. Before it you see the request, after it the answer. `fetch_add` is the atomic
version of "read, add, write", so no request gets lost when many arrive at once.

**The log gets the path, but not the query, the headers or the body.** Passwords and keys travel there. What is once in a log is
hard to get out again.

### Step 3: "are you well?"

Nobody watches your service all the time, but a machine can ask it every few seconds. It has two different questions:

```rust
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
```

- **Alive?** (`/healthz`) If not, the process is *restarted*. So the database is not asked here: if it is down, a restart of your
  service does not help, and it would only add to the trouble.
- **Ready?** (`/readyz`) If not, the service gets *no new requests* for a while, and nobody restarts it.
- **Metrics** (`/metrics`) are numbers over time: how many requests, how many failures. Prometheus is a program that collects them
  and draws curves.

A machine without `curl` can ask too: with the same program, `server healthcheck`.

```rust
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
```

### Step 4: nothing without a limit

```rust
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
```

- A body larger than 4 KiB gets 413. Without this somebody could fill your memory.
- Whoever has no answer after `timeout` gets 503, and the handler is dropped at its `.await`. That does no harm: a transaction
  that was not committed is rolled back.
- **The last `.layer` is the outermost.** The log is around the limits, so it also sees what the limits refuse.

### Step 5: stop without losing work

If somebody stops the service or replaces it with a new version, the process first gets the signal `SIGTERM`: "please end". If it is
still there after a while (10 seconds with Docker, 30 with Kubernetes), `SIGKILL` follows, and nobody can refuse that one.

```rust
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
```

- `CancellationToken` you know from your own tasks. Here one task waits for the signal, and everybody who holds a clone of the token
  learns about it: axum, and `/readyz`.
- `with_graceful_shutdown` takes no new connections and waits for the open requests. They end, because step 4 gave them a limit.
- `#[cfg(unix)]` compiles a part only for Linux and macOS; Windows has no `SIGTERM`.

The top of `main.rs` is now (if your server checks keys, keep its `mod` and `use` lines too):

```rust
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
use meterbook::day::Day;
use meterbook::{Kind, Reading, describe, exit_code, load, report};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower_http::timeout::TimeoutLayer;
use tracing_subscriber::EnvFilter;

use settings::Settings;
use store::{StoreError, Stored};
use watch::Counts;
```

[How a service stops after `SIGTERM`](pictures.yaml#shutdown)

> When a supermarket closes at 22:00, the staff lock the entrance, and the cashiers serve everyone who is already inside. The
> lights go out only after the last receipt. Nobody pulls the main breaker at ten (`SIGKILL`). And "does the building have power?"
> (`/healthz`) is a different question from "may new customers come in?" (`/readyz`). Where the picture breaks: a shop closes on a
> schedule and by people who look around. `SIGTERM` can come in any second, and no one is there to look.

## 4. Break it

**Stop at once.** In `serve`, write `std::process::exit(0);` instead of `stopping.cancel();`, and repeat the experiment with the half
reading:

```text
curl: (52) Empty reply from server
```

The client does not know whether its reading was saved. It has to send it again, and only because your `POST` can take the same
reading twice is that harmless.

**Turn the layers around.** Put the log *inside* the limits:

```rust
    let routes = routes.layer(middleware::from_fn_with_state(state.clone(), watch::observe));
    limits(routes, timeout).with_state(state)
```

Start with `METERBOOK__TIMEOUT_SECONDS=1` and send the half reading again. The client gets 503, but the log has no line about it. The
time limit dropped the handler *and* the log around it. Everything still compiles; the service has just become blind to its worst
requests. With the right order the log says:

```text
{"timestamp":"...","level":"INFO","fields":{"message":"request","method":"POST","path":"/readings","status":503,"millis":1003},...}
```

## A page for the bad night

One day the service breaks while you are away, or half asleep. Write one page before that (it is called a *runbook*) and
keep it next to the code:

```text
# Meterbook: when it does not work

Start:     METERBOOK__DATABASE=<file> server serve
Alive?     curl http://127.0.0.1:3000/healthz    no: restart it
Ready?     curl http://127.0.0.1:3000/readyz     no database: check the disk and the file
Errors?    search the log for "level":"ERROR"
Stop:      Ctrl+C or SIGTERM, wait for `stopped`
Back:      start the previous program; the database stays
Tell:      <who, and how to reach them>
```

Try every command on this page yourself at least once. After each breakdown, correct what did not help.

## Short rules

- Read settings once, at the start. Missing: a safe default. Wrong: stop, and name the variable.
- `127.0.0.1` answers only your own machine, `0.0.0.0` everybody who can reach it. Take the second one on purpose.
- Log facts as fields. Never log keys, passwords or whole bodies.
- Alive: does a restart help? Ready: may requests come?
- Every body, every wait and every queue has a limit.
- On `SIGTERM`: nothing new, finish what is open, close the database, end.
- A metric gets no names from users as a label: every new value makes a new series, without end.

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): a help desk that gives out numbered tickets. Its settings, a topic typed by a
stranger, a queue with a limit, the two health questions, counters for many threads, and a stop with a deadline.

```bash
cargo test -p service -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- If several copies of the service run behind a load balancer, it needs a moment to notice that one is no longer ready. Then one
  answers "not ready" first, waits a few seconds, and only then takes no new connections.
- The time limit counts from the moment the handler starts. A client that never finishes even the headers of its request can still
  hold a connection open, and the stop with it. A proxy in front of the service, or in the end `SIGKILL`, takes care of that.
- Real services use a crate for metrics. It also measures how long requests take, not only how many there are.
