//! Meterbook: a server that takes readings and answers with the report as JSON.
//!
//! Run it with `cargo run -p web-first -- <file> [add <day> <value> [new] | serve]`.

use std::env;
use std::fs;
use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio::sync::Mutex;

enum Kind {
    Ordinary,
    NewMeter,
}

struct Reading {
    day: String,
    value: u32,
    kind: Kind,
}

/// What the difference between two neighbouring readings means.
#[derive(Debug, PartialEq)]
enum Use {
    Units(u32),
    NewMeter,
    WentDown,
}

fn use_between(previous: &Reading, next: &Reading) -> Use {
    match next.kind {
        Kind::NewMeter => Use::NewMeter,
        Kind::Ordinary => match next.value.checked_sub(previous.value) {
            Some(units) => Use::Units(units),
            None => Use::WentDown,
        },
    }
}

/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => {
            readings.push(reading);
            Ok(())
        }
    }
}

/// Why a line is not a reading.
#[derive(Debug, PartialEq)]
enum LineError {
    WrongWords,
    NotANumber(String),
    NotNew(String),
}

fn reason(error: &LineError) -> String {
    match error {
        LineError::WrongWords => "expected a day, a value and maybe the word new".to_string(),
        LineError::NotANumber(word) => format!("`{word}` is not a value"),
        LineError::NotNew(word) => format!("`{word}` should be `new`"),
    }
}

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

fn parse_line(line: &str) -> Result<Reading, LineError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 {
        if parts[2] != "new" {
            return Err(LineError::NotNew(parts[2].to_string()));
        }
        Kind::NewMeter
    } else {
        return Err(LineError::WrongWords);
    };
    let Ok(value) = parts[1].parse::<u32>() else {
        return Err(LineError::NotANumber(parts[1].to_string()));
    };
    Ok(Reading {
        day: parts[0].to_string(),
        value,
        kind,
    })
}

/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    let mut readings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let reading = parse_line(line).map_err(|error| AppError::Line(index + 1, error))?;
        readings.push(reading);
    }
    Ok(readings)
}

fn to_line(reading: &Reading) -> String {
    match reading.kind {
        Kind::Ordinary => format!("{} {}\n", reading.day, reading.value),
        Kind::NewMeter => format!("{} {} new\n", reading.day, reading.value),
    }
}

fn to_text(readings: &[Reading]) -> String {
    let mut text = String::new();
    for reading in readings {
        text.push_str(&to_line(reading));
    }
    text
}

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

/// The day that ends the period with the most units, borrowed from `readings`.
fn highest(readings: &[Reading]) -> Option<(&str, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.as_str(), units));
            }
        }
    }
    best
}

fn load(path: &str) -> Result<Vec<Reading>, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Read)?;
    parse_text(&text)
}

fn save(path: &str, readings: &[Reading]) -> Result<(), AppError> {
    fs::write(path, to_text(readings)).map_err(AppError::Write)
}

/// Add the reading that `words` describe and save the file.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> Result<(), AppError> {
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}

/// The readings and the file they are saved in.
struct Book {
    path: String,
    readings: Vec<Reading>,
}

/// What every request can reach: the book, one user at a time.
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

async fn get_report(State(shared): State<Shared>) -> Json<Report> {
    let book = shared.lock().await;
    Json(make_report(&book.readings))
}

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

#[cfg(test)]
mod tests {
    use std::fs;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::{Book, app, load, parse_text};

    /// Send one reading to a fresh server over its own copy of a file; the status code.
    async fn post(name: &str, body: &'static str) -> Option<u16> {
        let file = std::env::temp_dir().join(format!("meterbook-{}-{name}", std::process::id()));
        fs::write(&file, "a 100\n").ok()?;
        let path = file.to_str()?.to_string();
        let readings = load(&path).ok()?;
        let request = Request::post("/readings")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .ok()?;
        let response = app(Book { path, readings }).oneshot(request).await.ok()?;
        let status = response.status().as_u16();
        let _ = to_bytes(response.into_body(), 10_000).await;
        let _ = fs::remove_file(file);
        Some(status)
    }

    #[tokio::test]
    async fn the_status_says_what_happened() {
        assert_eq!(post("ok", r#"{"day":"b","value":140}"#).await, Some(201));
        assert_eq!(post("down", r#"{"day":"b","value":1}"#).await, Some(409));
        assert_eq!(post("day", r#"{"day":"b c","value":140}"#).await, Some(422));
        assert_eq!(post("typo", r#"{"day":"b","valeu":140}"#).await, Some(422));
    }

    #[tokio::test]
    async fn a_save_failure_rolls_back_the_in_memory_reading() {
        let path = std::env::temp_dir()
            .join(format!("meterbook-missing-{}", std::process::id()))
            .join("readings.txt")
            .to_string_lossy()
            .into_owned();
        let readings = parse_text("a 100\n").expect("readings");
        let router = app(Book { path, readings });

        let request = Request::post("/readings")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"day":"b","value":140}"#))
            .expect("a request");
        let response = router.clone().oneshot(request).await.expect("an answer");
        assert_eq!(response.status().as_u16(), 500);
        let body = to_bytes(response.into_body(), 10_000)
            .await
            .expect("a short body");
        let text = String::from_utf8_lossy(&body);
        assert_eq!(text, "the server failed, see its log");

        let request = Request::get("/report")
            .body(Body::empty())
            .expect("a request");
        let response = router.oneshot(request).await.expect("an answer");
        assert_eq!(response.status().as_u16(), 200);
        let body = to_bytes(response.into_body(), 10_000)
            .await
            .expect("a short body");
        let text = String::from_utf8_lossy(&body);
        assert_eq!(text, r#"{"periods":[],"highest":null}"#);
    }
}
