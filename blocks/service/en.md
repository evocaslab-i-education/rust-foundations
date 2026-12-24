# Production service

> **You need first:** [Backend](../backend/en.md).

A program that answers requests on your machine is not yet a service you can run for others. A service has to start
with the right settings, say what it is doing, say whether it is healthy, stop without losing work and survive bad
input. This block builds all of that around a small ticket queue for a help desk. The example is in
[`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p service                 # sends a few requests inside the program
cargo run -p service -- serve        # listens on 127.0.0.1:3000
cargo test -p service
curl -X POST -H 'content-type: application/json' -d '{"topic":"printer"}' http://127.0.0.1:3000/tickets
```

## Configuration

Read every setting once, at start, into one typed struct. Give safe defaults, and **stop at once** with the name of
the variable when a value is wrong: a failure at start is much easier to fix than one at night.

The example takes a lookup function instead of reading the environment directly:

```rust
let config = Config::from_lookup(|name| std::env::var(name).ok())?;
```

A test passes a closure, so tests do not change the real environment (which all tests share). The default address
is `127.0.0.1`; listen on `0.0.0.0` only when you mean to accept outside traffic, as in a container.

## Structured logs

A log that a machine can filter has fields, not only sentences. `tracing_subscriber::fmt().json()` writes one JSON
object per line, and `RUST_LOG` chooses the level (`env-filter` feature).

The middleware logs the method, path and status of every request. Do not log bodies, headers with tokens or query
strings with secrets. Personal data in logs is hard to remove later.

## Health, readiness, metrics

- **Liveness** (`/healthz`): the process answers. When it fails, the platform restarts the process. Keep it cheap
  and do not check the database here, or one database problem restarts every instance.
- **Readiness** (`/readyz`): send new traffic here? It may check what a request needs, and it says no during
  shutdown.
- **Metrics** (`/metrics`): numbers over time, such as request and error counts, latency and queue length. The
  example writes the Prometheus text format by hand; real services use a metrics crate. Watch for errors, latency,
  traffic and how full the resources are. Never put user input into a label: every new value makes a new series.

## Limits, timeouts and input

Everything that comes from outside needs a bound:

```rust
router
    .layer(DefaultBodyLimit::max(4 * 1024))
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, timeout))
```

The body limit refuses large requests (413). The timeout stops waiting for a slow handler. The queue has a maximum
length; when it is full the service answers 503 instead of growing until it runs out of memory. Outgoing calls
(database, other services) need their own timeouts too. Validate input at the edge: trim it, check its length and
characters, then trust your own types.

In middleware order, the last `.layer` is the outermost, so the logging layer sees the timeout's answer too.

## Graceful shutdown

When a new version is deployed, the platform sends `SIGTERM` and, after a grace period, `SIGKILL`. A good service
stops accepting new requests, finishes the open ones and exits.

```rust
axum::serve(listener, app)
    .with_graceful_shutdown(async { stop_signal().await })
    .await?;
```

The signal future waits for Ctrl+C or `SIGTERM`. The open requests are bounded by the timeout above. Behind a load
balancer it helps to report "not ready" first and to wait a few seconds before you stop accepting; the example
stops accepting at once, to stay short. Tasks you spawned yourself need their own shutdown (a cancellation token or
a `JoinSet` with a deadline).

## Building a container

The [`Dockerfile`](code/Dockerfile) has two stages: the first compiles with the Rust toolchain, the second copies
only the binary into a small Debian image. Build from the repository root:

```bash
docker build -f blocks/service/code/Dockerfile -t ticket-queue .
docker run --rm -p 127.0.0.1:3000:3000 ticket-queue
```

Points to notice: the build uses `--locked` so that it gets the recorded versions; the service runs as its own user,
not root; `ENTRYPOINT` uses the list form, so the program receives `SIGTERM` itself; the file
`Dockerfile.dockerignore` keeps `target/` out of the build. Do not copy secrets into an image: pass them when the container runs.

The `--mount=type=cache` lines make the next build faster: Docker keeps the downloaded crates and the compiled
dependencies on your machine, outside the image, so a change in your code recompiles only your code.

## Exercises

Solve the seven exercises in [`code/src/lib.rs`](code/src/lib.rs): settings, topic validation, the bounded queue
(two methods), request counters (two methods) and draining tasks at shutdown. Then run:

```bash
cargo test -p service -- --ignored
```
