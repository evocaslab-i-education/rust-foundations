# A service for real users

> **You need first:** [Backend](../backend/en.md), [Concurrency and async](../concurrency/en.md), [Ecosystem](../ecosystem/en.md).

A program that answers requests on your machine is not yet a service you can run for others ("in production", as
developers say). A service has to start with the right settings, say what it is doing, say whether it is healthy, stop
without losing work and survive bad input. This block builds all of that around a small service that books seats for a
workshop. The example is in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p service                 # sends a few requests inside the program
cargo test -p service
```

Then start the server. It runs until you stop it (Ctrl+C), so send the request from a second terminal:

```bash
cargo run -p service -- serve        # listens on 127.0.0.1:3000
```

```bash
curl -X POST -H 'content-type: application/json' -d '{"name":"Ada"}' http://127.0.0.1:3000/bookings
```

## Configuration

Read every setting once, at start, into one typed struct. Give safe defaults, and **stop at once** with the name of
the variable when a value is wrong: a failure at start is much easier to fix than one at night.

The example takes a lookup function instead of reading the environment directly:

```rust
let config = Config::from_lookup(|name| std::env::var(name).ok())?;
```

A test passes a closure, so tests do not change the real environment (which all tests share). The default address
is `127.0.0.1`; listen on `0.0.0.0` only when you mean to accept requests from outside, as in a container.

Start each name with the name of your program, then two underscores: `BOOKINGS__BIND_ADDR`,
`BOOKINGS__SEATS`, `BOOKINGS__TIMEOUT_SECONDS`. A bare name such as `PORT` or `TIMEOUT` may already mean
something to another program, and the prefix lets one `env | grep ^BOOKINGS__` list all your settings. Names that
a library defines, such as `RUST_LOG`, stay as they are.

## Structured logs

A log that a machine can filter has fields, not only sentences. `tracing_subscriber::fmt().json()` writes one JSON
object per line, and `RUST_LOG` chooses the level (`env-filter` feature).

The middleware logs the method, path and status of every request. Do not log bodies, headers with tokens or query
strings with secrets. Personal data in logs is hard to remove later.

## Health, readiness, metrics

- **Liveness** (`/healthz`): the process answers. When it fails, the platform restarts the process. Keep it cheap
  and do not check the database here, or one database problem restarts every instance.
- **Readiness** (`/readyz`): send new requests here? It may check what a request needs, and it says no during
  shutdown.
- **Metrics** (`/metrics`): numbers over time, such as request and error counts, latency and queue length. The example
  writes the Prometheus text format by hand; real services use a metrics crate. Watch for errors, latency, the number of
  requests and how full the resources are. Never put user input into a label: every new value makes a new series.

## Limits, timeouts and input

Everything that comes from outside needs a bound:

```rust
router
    .layer(DefaultBodyLimit::max(4 * 1024))
    .layer(TimeoutLayer::with_status_code(StatusCode::SERVICE_UNAVAILABLE, timeout))
```

The body limit refuses large requests (413). The timeout stops waiting for a slow handler. The number of seats
bounds the list; when all are taken the service answers 409 instead of growing until it runs out of memory. Outgoing calls
(database, other services) need their own timeouts too. Validate input at the edge: trim it, check its length and
characters, then trust your own types. A request type also refuses fields that it does not know
(`#[serde(deny_unknown_fields)]`), so that a misspelled field is an error and is not lost silently.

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

[How a service stops after `SIGTERM`](pictures.yaml#shutdown)

> When a supermarket closes at 22:00, staff lock the entrance a few minutes early so no new shoppers walk in
> (`/readyz` says not ready), while cashiers finish serving everyone already in the aisles (draining open requests).
> They switch off the lights only after the last receipt instead of pulling the main breaker at ten (`SIGKILL`)
> mid-checkout. Checking whether the building has power (`/healthz`) is also separate from checking whether the card
> reader is online (`/readyz`). Where the picture breaks: a shop closes on a schedule, while `SIGTERM` can arrive at
> any second during a deploy, so draining and timeouts must happen automatically.

## Building a container

The [`Dockerfile`](code/Dockerfile) has two stages: the first compiles with the Rust toolchain, the second copies
only the binary into a small distroless image. Build from the repository root:

```bash
docker build -f blocks/service/code/Dockerfile -t seat-booking .
docker run --rm -p 127.0.0.1:3000:3000 seat-booking
```

Points to notice:

- **Copy only what is needed.** The build stage copies only the manifest, the lock file and the crates, not `COPY . .`.
  `Dockerfile.dockerignore` keeps everything else out, so a new file at the root does not reach the build stage and a
  changed document does not start a new build. The final image only ever gets the binary.
- **A small runtime.** The distroless image has the C library and certificates, but no shell and no package
  manager: less to update and less for an intruder to use. The service runs as a user that is not root. You cannot
  open a shell in it, so make the logs good enough.
- **A health check.** `HEALTHCHECK` tells Docker whether the service is ready, not only whether the process
  exists. There is no `curl` here, so the same program has a `healthcheck` command that asks `/readyz`.
- The build uses `--locked` to get the recorded versions. `ENTRYPOINT` uses the list form, so the program receives
  `SIGTERM` itself. Do not copy secrets into an image: pass them when the container runs.

The `--mount=type=cache` lines make the next build faster: Docker keeps the downloaded crates and the compiled
dependencies on your machine, outside the image, so a change in your code recompiles only your code.

## Exercises

Solve the seven exercises in [`code/src/lib.rs`](code/src/lib.rs): settings, topic validation, the bounded queue
(two methods), request counters (two methods) and draining tasks at shutdown. Then run:

```bash
cargo test -p service -- --ignored
```
