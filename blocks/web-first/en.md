# A first web service

> **You need first:** [Error handling](../errors/en.md).

Last time the program learned to say what went wrong. Now other devices should be able to send readings: the same
program starts a **server**, which waits for requests over the network and answers them.

**In short:** a request has a method (`GET` asks, `POST` sends) and a path (`/report`). The server calls the function
you chose for them and sends back a **status code** (a number that says how it went) and a body.

**New here:** routes, JSON, state shared between requests, status codes.

**Three recipes.** Some lines here you use before you can fully explain them: `async` with `.await`,
`Arc<Mutex<...>>` and `#[derive(Serialize, Deserialize)]`. Each gets one sentence now; the first two are taught in
"Concurrency and async".

## 1. Run it

In the course folder, start the server on a copy of the data:

```bash
mkdir -p target
cp blocks/web-first/code/data/readings.txt target/web.txt
cargo run -p web-first -- target/web.txt serve
```

```text
listening on http://127.0.0.1:3000
```

`127.0.0.1` is your own computer: nobody else can reach this server. Leave it running and open a **second** terminal.
`curl` is a program that sends requests; `-w ' (%{http_code})\n'` makes it print the status code after the answer.

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

```text
{"periods":[{"from":"2026-01-31","to":"2026-02-28","result":"used 140"},{"from":"2026-02-28","to":"2026-03-31","result":"used 150"},{"from":"2026-03-31","to":"2026-04-15","result":"new meter"},{"from":"2026-04-15","to":"2026-04-30","result":"used 60"}],"highest":{"day":"2026-03-31","units":150}} (200)
```

This text format is **JSON**: `{...}` holds named fields, `[...]` holds a list. 200 means "here is what you asked for".

> The commands are written for a Linux or macOS terminal. On Windows use Git Bash: PowerShell treats quotes
> differently.

## 2. Predict

Send one reading. What status will come back, and what changes in `target/web.txt`? Write it down, then run. Then run
the same command **again** and predict first.

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":180}'
```

`-H` adds a **header**, a line that describes the request: here "the body is JSON". `-d` is the body; with it `curl`
uses `POST`. Stop the server with Ctrl+C when you are done.

## 3. Build

Go on in your own `meterbook` package. The whole program of each step is in [`code/examples`](code/examples), and that
of the last one is [`code/src/main.rs`](code/src/main.rs). As before, an item with the same name is **replaced**, and
a new one is added.
Copy [`code/data/readings.txt`](code/data/readings.txt) to your folder again, so that your answers match the text.

The standard library has no web server, so the program takes **crates** (libraries of other people). `cargo add`
writes each into `Cargo.toml`, with the parts (`features`) we need. The first time this needs the network.

```bash
cargo add axum@0.8.9 --no-default-features --features http1,json,tokio
cargo add tokio@1.54.2 --no-default-features --features macros,net,rt-multi-thread,sync
```

`axum` is the web server, `tokio` runs many waiting tasks at once.

### Step 1: a server that answers

Add these lines at the top of the file:

```rust
use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
```

The server can fail too (the port is taken), so `AppError`, `describe` and `exit_code` learn one more variant,
`Listen`, and the usage line mentions the new command:

```rust
/// Everything that can stop the program.
#[derive(Debug)]
enum AppError {
    Usage,
    Read(io::Error),
    Line(usize, LineError),
    Input(LineError),
    WentDown(u32),
    Write(io::Error),
    Listen(io::Error),
}

fn describe(error: &AppError) -> String {
    match error {
        AppError::Usage => "usage: <file> [add <day> <value> [new] | serve]".to_string(),
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
        AppError::Input(error) => reason(error),
        AppError::WentDown(last) => format!("not added: the last value is already {last}"),
        AppError::Write(cause) => format!("cannot write the file: {cause}"),
        AppError::Listen(cause) => format!("cannot serve: {cause}"),
    }
}

/// 2: what the program was given is wrong. 1: the system failed.
fn exit_code(error: &AppError) -> u8 {
    match error {
        AppError::Usage | AppError::Line(..) | AppError::Input(_) | AppError::WentDown(_) => 2,
        AppError::Read(_) | AppError::Write(_) | AppError::Listen(_) => 1,
    }
}
```

Now the server itself:

```rust
fn app() -> Router {
    Router::new().route("/", get(|| async { "meterbook is running\n" }))
}

async fn serve() -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(AppError::Listen)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app()).await.map_err(AppError::Listen)
}
```

- A **route** joins a path to a handler: here `GET /` gets the handler that answers with a fixed text. `|| async { ... }`
  is a closure without parameters.
- `TcpListener::bind` takes the **port** 3000: a number that says which program on the computer a connection is for.
- **Recipe: `async` and `.await`.** A server mostly waits. An `async fn` is a function that can pause while it waits,
  and `.await` is the place where it may pause and where you get its result.

`run` learns the word `serve`, and it becomes `async`, because it waits for the server:

```rust
async fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add" && args[1] != "serve") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 && args[1] == "serve" {
        return serve().await;
    }
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..])?;
    }
    report(&readings);
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            ExitCode::from(exit_code(&error))
        }
    }
}
```

`#[tokio::main]` is the other half of the recipe: it lets `main` be `async` and starts the machinery that runs it.

```bash
cargo run -- readings.txt serve
```

In the second terminal:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/
```

```text
meterbook is running
 (200)
```

Stop the server with Ctrl+C before each new step.

### Step 2: the report as JSON

The command line and the server must show the same report, so first build the report as a **value**, and only then
print it or send it. A third crate, `serde`, turns values into JSON and back:

```bash
cargo add serde@1.0.230 --features derive
```

Change the top lines to:

```rust
use std::env;
use std::fs;
use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use tokio::net::TcpListener;
use tokio::sync::Mutex;
```

`use axum::{Json, Router};` brings in two names from one place. Then:

```rust
/// The use between two neighbouring readings, as the report says it.
#[derive(Serialize)]
struct Period {
    from: String,
    to: String,
    result: String,
}

#[derive(Serialize)]
struct Highest {
    day: String,
    units: u32,
}

/// The whole report: printed by the command line, sent as JSON by the server.
#[derive(Serialize)]
struct Report {
    periods: Vec<Period>,
    highest: Option<Highest>,
}

fn make_report(readings: &[Reading]) -> Report {
    let mut periods = Vec::new();
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        let result = match use_between(previous, next) {
            Use::Units(units) => format!("used {units}"),
            Use::NewMeter => "new meter".to_string(),
            Use::WentDown => "the reading went down".to_string(),
        };
        periods.push(Period {
            from: previous.day.clone(),
            to: next.day.clone(),
            result,
        });
    }
    let highest = highest(readings).map(|(day, units)| Highest {
        day: day.to_string(),
        units,
    });
    Report { periods, highest }
}

fn report(readings: &[Reading]) {
    let report = make_report(readings);
    for period in &report.periods {
        println!("{} .. {}: {}", period.from, period.to, period.result);
    }
    match report.highest {
        Some(highest) => println!("highest: {} units, up to {}", highest.units, highest.day),
        None => println!("nothing to compare yet"),
    }
}
```

- **Recipe: `#[derive(Serialize)]`** writes the code that turns the struct into JSON. The names of the fields become the
  names in the JSON, in the same order.
- `Option`'s `map` changes the value inside `Some` and leaves `None` as it is.
- `for period in &report.periods` borrows each element, so the report stays whole.

Each request is handled on its own, but all of them need the same readings:

```rust
type Shared = Arc<Mutex<Vec<Reading>>>;

async fn get_report(State(shared): State<Shared>) -> Json<Report> {
    let readings = shared.lock().await;
    Json(make_report(&readings))
}

fn app(readings: Vec<Reading>) -> Router {
    Router::new()
        .route("/report", get(get_report))
        .with_state(Arc::new(Mutex::new(readings)))
}

async fn serve(readings: Vec<Reading>) -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(AppError::Listen)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(readings))
        .await
        .map_err(AppError::Listen)
}
```

- `type` gives a long type a short name.
- **Recipe: `Arc<Mutex<...>>`.** `Arc` lets many tasks own one value together. `Mutex` lets only one of them at a time
  touch it: `lock().await` waits for its turn, and the turn ends when `readings` goes out of scope.
- `with_state` hands the shared value to the handlers. In `State(shared): State<Shared>` the part before `:` is a
  pattern that takes the value out of `State`.
- `Json<Report>` as the return type sends the report as JSON.

In `run`, hand the readings to the server: replace `return serve().await;` with `return serve(readings).await;`.

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

You get the JSON of "Run it" (200). `cargo run -- readings.txt` without `serve` still prints the text report.

### Step 3: a reading arrives

Change two of the `use` lines and add one:

```rust
use axum::http::StatusCode;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
```

The server now needs the path too, to save the file. It also needs a type for what comes in:

```rust
/// The readings and the file they are saved in.
struct Book {
    path: String,
    readings: Vec<Reading>,
}

type Shared = Arc<Mutex<Book>>;

/// The body of `POST /readings`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewReading {
    day: String,
    value: u32,
    #[serde(default)]
    new: bool,
}

/// Check input from the network with the same rules as a line of the file.
fn to_reading(input: &NewReading) -> Result<Reading, AppError> {
    let new = if input.new { " new" } else { "" };
    let line = format!("{} {}{new}", input.day, input.value);
    parse_line(&line).map_err(AppError::Input)
}
```

- `#[derive(Deserialize)]` is the opposite direction of the recipe: JSON into a struct.
- `deny_unknown_fields` refuses a misspelled field instead of dropping it without a word. `default` lets the client
  leave `new` out: a `bool` is `false` then.
- **Input from the network is not trusted.** A `day` with a space or a new line inside would damage the file. So
  `to_reading` builds a line and checks it with the same `parse_line` that reads the file.

```rust
async fn get_report(State(shared): State<Shared>) -> Json<Report> {
    let book = shared.lock().await;
    Json(make_report(&book.readings))
}

async fn add_reading(
    State(shared): State<Shared>,
    Json(input): Json<NewReading>,
) -> Result<(StatusCode, Json<Report>), (StatusCode, String)> {
    let reading =
        to_reading(&input).map_err(|error| (StatusCode::BAD_REQUEST, describe(&error)))?;
    let mut book = shared.lock().await;
    add(&mut book.readings, reading)
        .map_err(|error| (StatusCode::BAD_REQUEST, describe(&error)))?;
    if let Err(error) = save(&book.path, &book.readings) {
        book.readings.pop();
        return Err((StatusCode::BAD_REQUEST, describe(&error)));
    }
    Ok((StatusCode::CREATED, Json(make_report(&book.readings))))
}

fn app(book: Book) -> Router {
    Router::new()
        .route("/report", get(get_report))
        .route("/readings", post(add_reading))
        .with_state(Arc::new(Mutex::new(book)))
}

async fn serve(book: Book) -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(AppError::Listen)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(book))
        .await
        .map_err(AppError::Listen)
}
```

The handler returns a `Result`: on the left the status and the report, on the right the status and a message, both as
a tuple. `Json(input)` reads the body into a `NewReading`; it must be the **last** parameter. When the file cannot be
written, `pop()` takes the reading off the list again, so that the memory and the file agree.

Last, `run` builds the `Book`:

```rust
async fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add" && args[1] != "serve") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 && args[1] == "serve" {
        let book = Book {
            path: path.clone(),
            readings,
        };
        return serve(book).await;
    }
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..])?;
    }
    report(&readings);
    Ok(())
}
```

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
```

```text
not added: the last value is already 65 (400)
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":180}'
```

The answer is the new report, with the status `(201)`, "created", and the line is in `readings.txt`.

### Step 4: the status code says whose turn it is

Everything that fails is 400 now. A client program decides what to do next by the code: 4xx means "change your
request", 5xx means "the server failed, the request may be fine".

```rust
/// The status code for an error, and what to tell the client.
fn reply(error: &AppError) -> (StatusCode, String) {
    match error {
        AppError::Input(_) => (StatusCode::UNPROCESSABLE_ENTITY, describe(error)),
        AppError::WentDown(_) => (StatusCode::CONFLICT, describe(error)),
        _ => {
            eprintln!("error: {}", describe(error));
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the server failed, see its log".to_string(),
            )
        }
    }
}

async fn add_reading(
    State(shared): State<Shared>,
    Json(input): Json<NewReading>,
) -> Result<(StatusCode, Json<Report>), (StatusCode, String)> {
    let reading = to_reading(&input).map_err(|error| reply(&error))?;
    let mut book = shared.lock().await;
    add(&mut book.readings, reading).map_err(|error| reply(&error))?;
    if let Err(error) = save(&book.path, &book.readings) {
        book.readings.pop();
        return Err(reply(&error));
    }
    Ok((StatusCode::CREATED, Json(make_report(&book.readings))))
}
```

409 ("conflict"): the request disagrees with the data that is there. 422: the JSON was read, but what it says makes no
sense. For a failure of the server the client gets no details: they go to the server's own output.

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-06-30","value":100}'
```

```text
not added: the last value is already 180 (409)
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026 06 30","value":200}'
```

```text
expected a day, a value and maybe the word new (422)
```

Some answers you did not write; `axum` gives them by itself before your handler runs: 400 for broken JSON, 415 without
the `content-type` header, 422 for JSON of the wrong shape, 404 for an unknown path.

> A client that gets no answer may send the same reading again, and the program adds it twice (`used 0`). A later
> block, with a database, repairs this.

## 4. Break it

For a moment swap the two parameters of `add_reading`, so that `Json(input)` comes first, and build:

```bash
cargo build
```

The message is long. Its first line:

```text
error[E0277]: the trait bound `fn(Json<NewReading>, State<_>) -> _ {add_reading}: Handler<_, _>` is not satisfied
```

It means: "this function cannot be a handler". Why? A parameter that reads the **body** uses it up, so only the last
one may do it. The compiler does not say that here; remember it when `post(...)` refuses your function. It also suggests
`#[axum::debug_handler]`, which explains more but exists only with `axum`'s `macros` feature
(`cargo add axum@0.8.9 --features macros`). Swap them back.

> At a café counter, reading the order board (GET /report) changes nothing, while placing an order (POST /readings)
> hands over a filled slip (JSON) and expects a clear reply: "accepted" (201), "this slip makes no sense" (422), or
> "the coffee machine broke" (500). Baristas update the shared order board one at a time (Mutex) so two orders do not
> overwrite each other. Where the picture breaks: at a counter you can chat to clear up a typo, while a network client
> decides what to do next solely from the status code.

## 5. Your turn

Two tools for them: `text.trim()` removes the spaces at both ends, and `for item in list.iter_mut()` lets you change the
elements of a list while you walk over it.

Five tasks on another subject, the score board of a quiz (in the last one, when teams have equal points, the team
listed first wins), in [`code/src/lib.rs`](code/src/lib.rs). Their tests send
requests to the routes without a network:

```bash
cargo test -p web-first -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- In the standard course the next block is "Traits and types": the program learns to count what the units
  cost.
- The "quick start" path ends here: you have a small web service.
