//! Meterbook as a server that keeps its readings in a database.
//!
//! Run it with `cargo run -p backend -- <database> import <file>` or `... <database> serve`.

mod store;

use std::env;
use std::process::ExitCode;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use backend::meterbook::day::Day;
use backend::meterbook::{Kind, Reading, describe, exit_code, load, report};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::net::TcpListener;

use store::{StoreError, Stored};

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
                eprintln!("error: {error}");
                let message = "the server failed, see its log".to_string();
                (StatusCode::INTERNAL_SERVER_ERROR, message)
            }
        };
        (status, message).into_response()
    }
}

async fn get_readings(State(pool): State<SqlitePool>) -> Result<Json<Vec<ReadingJson>>, ApiError> {
    let readings = store::all(&pool).await?;
    Ok(Json(readings.iter().map(ReadingJson::from).collect()))
}

async fn add_reading(
    State(pool): State<SqlitePool>,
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
    let status = match store::put(&pool, &reading).await? {
        Stored::Added => StatusCode::CREATED,
        Stored::AlreadyThere => StatusCode::OK,
    };
    Ok((status, Json(ReadingJson::from(&reading))))
}

async fn get_report(State(pool): State<SqlitePool>) -> Result<String, ApiError> {
    let readings = store::all(&pool).await?;
    Ok(report(&readings).join("\n"))
}

fn app(pool: SqlitePool) -> Router {
    Router::new()
        .route("/readings", get(get_readings).post(add_reading))
        .route("/report", get(get_report))
        .with_state(pool)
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

async fn import(database: &str, file: &str) -> Result<(), StoreError> {
    let readings = load(file)?;
    let pool = store::open(database).await?;
    let added = store::import(&pool, &readings).await?;
    println!("{added} new, {} already there", readings.len() - added);
    Ok(())
}

async fn serve(database: &str) -> Result<(), Stop> {
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    let failed = |error| (format!("cannot serve: {error}"), 1);
    let listener = TcpListener::bind("127.0.0.1:3000").await.map_err(failed)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(pool)).await.map_err(failed)
}

async fn run(args: &[String]) -> Result<(), Stop> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [database, "import", file] => import(database, file).await.map_err(|error| stop(&error)),
        [database, "serve"] => serve(database).await,
        _ => Err(("usage: <database> import <file> | serve".to_string(), 2)),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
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
    use std::path::PathBuf;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use backend::meterbook::day::Day;
    use backend::meterbook::{Kind, Reading};
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use super::app;
    use super::store::{StoreError, all, import, open};

    /// A new database file, a different one for each test, deleted at its end.
    struct Database {
        file: PathBuf,
        pool: SqlitePool,
    }

    impl Drop for Database {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.file);
        }
    }

    async fn database(name: &str) -> Database {
        let file = std::env::temp_dir().join(format!("backend-{}-{name}.db", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let pool = open(&file.to_string_lossy()).await.expect("a new database");
        Database { file, pool }
    }

    async fn send(pool: &SqlitePool, request: Request<Body>) -> (u16, String) {
        let response = app(pool.clone()).oneshot(request).await.expect("an answer");
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), 10_000)
            .await
            .expect("a body");
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    async fn post(pool: &SqlitePool, body: &str) -> u16 {
        let request = Request::post("/readings")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("a request");
        send(pool, request).await.0
    }

    async fn get(pool: &SqlitePool, path: &str) -> (u16, String) {
        let request = Request::get(path).body(Body::empty()).expect("a request");
        send(pool, request).await
    }

    fn reading(day: &str, value: u32) -> Reading {
        Reading {
            day: Day::parse(day).expect("a real day"),
            value,
            kind: Kind::Ordinary,
        }
    }

    #[tokio::test]
    async fn the_same_reading_twice_is_stored_once() {
        let db = database("twice").await;
        let pool = &db.pool;
        let body = r#"{"day":"2026-05-31","value":60}"#;
        assert_eq!(post(pool, body).await, 201);
        assert_eq!(post(pool, r#"{"day":"2026-06-30","value":70}"#).await, 201);
        assert_eq!(post(pool, body).await, 200);
        let expected = r#"[{"day":"2026-05-31","value":60,"new":false},{"day":"2026-06-30","value":70,"new":false}]"#;
        assert_eq!(get(pool, "/readings").await, (200, expected.to_string()));
    }

    #[tokio::test]
    async fn the_status_says_what_happened() {
        let db = database("status").await;
        let pool = &db.pool;
        let cases = [
            (r#"{"day":"2026-05-31","value":60}"#, 201),
            (r#"{"day":"2026-05-31","value":61}"#, 409),
            (r#"{"day":"2026-05-30","value":61}"#, 409),
            (r#"{"day":"2026-06-30","value":59}"#, 409),
            (r#"{"day":"31.12.2026","value":99}"#, 422),
            (r#"{"day":"2026-06-30","valeu":99}"#, 422),
            (r#"{"day":"2026-06-30","value":-1}"#, 422),
            ("{", 400),
            (r#"{"day":"2026-06-30","value":5,"new":true}"#, 201),
        ];
        for (body, expected) in cases {
            assert_eq!(post(pool, body).await, expected, "{body}");
        }
        let (status, report) = get(pool, "/report").await;
        assert_eq!(status, 200);
        assert_eq!(
            report,
            "2026-05-31 .. 2026-06-30: new meter\nnothing to compare yet"
        );
    }

    #[tokio::test]
    async fn a_failed_import_leaves_nothing_behind() {
        let db = database("import").await;
        let pool = &db.pool;
        let good = [reading("2026-01-31", 5), reading("2026-02-28", 9)];
        let mut bad = good.to_vec();
        bad.push(reading("2026-03-31", 7));
        let refused = import(pool, &bad).await;
        assert!(matches!(refused, Err(StoreError::Refused(_))));
        assert_eq!(all(pool).await.expect("rows"), []);
        assert_eq!(import(pool, &good).await.expect("an import"), 2);
        assert_eq!(import(pool, &good).await.expect("an import"), 0);
        assert_eq!(all(pool).await.expect("rows"), good);
    }

    #[tokio::test]
    async fn the_readings_survive_a_restart() {
        let db = database("restart").await;
        import(&db.pool, &[reading("2026-01-31", 5)])
            .await
            .expect("an import");
        db.pool.close().await;
        let again = open(&db.file.to_string_lossy())
            .await
            .expect("the old database");
        assert_eq!(all(&again).await.expect("rows"), [reading("2026-01-31", 5)]);
    }

    #[tokio::test]
    async fn many_clients_at_once_do_not_break_the_rules() {
        let db = database("many").await;
        let pool = &db.pool;
        let mut tasks = tokio::task::JoinSet::new();
        for day in 1..=28 {
            let pool = pool.clone();
            tasks.spawn(async move {
                let body = format!(r#"{{"day":"2026-05-{day:02}","value":{}}}"#, 100 - day);
                post(&pool, &body).await
            });
        }
        let answers = tasks.join_all().await;
        let added = answers.iter().filter(|status| **status == 201).count();
        assert_eq!(added, 1, "{answers:?}");
        assert!(answers.iter().all(|status| [201, 409].contains(status)));
    }

    #[tokio::test]
    async fn a_failure_of_the_database_is_not_explained_to_the_client() {
        let db = database("broken").await;
        let pool = &db.pool;
        sqlx::query("DROP TABLE readings")
            .execute(pool)
            .await
            .expect("no table");
        let answer = get(pool, "/readings").await;
        assert_eq!(answer, (500, "the server failed, see its log".to_string()));
    }

    #[tokio::test]
    async fn a_damaged_row_is_not_shown_to_the_client() {
        let db = database("damaged").await;
        let pool = &db.pool;
        sqlx::query("INSERT INTO readings VALUES ('not-a-day', 1, 0)")
            .execute(pool)
            .await
            .expect("a row");
        let answer = get(pool, "/readings").await;
        assert_eq!(answer, (500, "the server failed, see its log".to_string()));
    }
}
