//! Web first, step 2: the report as JSON.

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

/// What every request can reach: the readings, one user at a time.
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

async fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add" && args[1] != "serve") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 && args[1] == "serve" {
        return serve(readings).await;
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
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::{app, parse_text};

    #[tokio::test]
    async fn the_report_is_json() {
        let readings = parse_text("a 100\nb 140\n").unwrap_or_default();
        let mut text = String::new();
        if let Ok(request) = Request::get("/report").body(Body::empty())
            && let Ok(response) = app(readings).oneshot(request).await
            && let Ok(bytes) = to_bytes(response.into_body(), 10_000).await
        {
            text = String::from_utf8_lossy(&bytes).into_owned();
        }
        assert_eq!(
            text,
            r#"{"periods":[{"from":"a","to":"b","result":"used 40"}],"highest":{"day":"b","units":40}}"#
        );
    }
}
