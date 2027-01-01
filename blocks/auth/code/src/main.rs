//! Meterbook as a server that knows who is asking.
//!
//! Run it with `cargo run -p auth -- <database> import <file> | add-key <name> read|write |
//! take-back <name> | add-person <name> | serve`.

mod keys;
mod people;
mod store;

use std::env;
use std::process::ExitCode;

use auth::meterbook::day::Day;
use auth::meterbook::{Kind, Reading, describe, exit_code, load, report};
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::net::TcpListener;

use keys::{Caller, Token};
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
pub enum ApiError {
    /// The JSON was read, but this is not a day.
    NotADay(String),
    /// No key, or not a good one.
    WhoAreYou,
    /// A good key that does not allow this.
    ReadOnly,
    /// The name or the password is wrong.
    LoginFailed,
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
            ApiError::WhoAreYou => {
                let hint = [(header::WWW_AUTHENTICATE, "Bearer")];
                return (StatusCode::UNAUTHORIZED, hint, "a valid key is needed").into_response();
            }
            ApiError::ReadOnly => (StatusCode::FORBIDDEN, "this key may only read".to_string()),
            ApiError::LoginFailed => (
                StatusCode::UNAUTHORIZED,
                "the name or the password is wrong".to_string(),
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

/// A handler that takes a `Caller` runs only for somebody with a good key.
impl FromRequestParts<SqlitePool> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &SqlitePool,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(Token::from_header)
            .ok_or(ApiError::WhoAreYou)?;
        keys::check(pool, &token).await?.ok_or(ApiError::WhoAreYou)
    }
}

/// Somebody who may also write.
struct Writer(Caller);

impl FromRequestParts<SqlitePool> for Writer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &SqlitePool,
    ) -> Result<Self, Self::Rejection> {
        let caller = Caller::from_request_parts(parts, pool).await?;
        if caller.may_write {
            Ok(Writer(caller))
        } else {
            Err(ApiError::ReadOnly)
        }
    }
}

async fn get_readings(
    _caller: Caller,
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<ReadingJson>>, ApiError> {
    let readings = store::all(&pool).await?;
    Ok(Json(readings.iter().map(ReadingJson::from).collect()))
}

async fn add_reading(
    Writer(caller): Writer,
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
        Stored::Added => {
            println!("{} added the reading of {}", caller.name, reading.day);
            StatusCode::CREATED
        }
        Stored::AlreadyThere => StatusCode::OK,
    };
    Ok((status, Json(ReadingJson::from(&reading))))
}

async fn get_report(_caller: Caller, State(pool): State<SqlitePool>) -> Result<String, ApiError> {
    let readings = store::all(&pool).await?;
    Ok(report(&readings).join("\n"))
}

/// What a person sends to log in. No `Debug`: a password must not get into a log.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Login {
    name: String,
    password: String,
}

/// The new key, and for how many seconds it is good.
#[derive(Serialize)]
struct Session {
    token: String,
    seconds: i64,
}

async fn login(
    State(pool): State<SqlitePool>,
    Json(input): Json<Login>,
) -> Result<Json<Session>, ApiError> {
    let token = people::login(&pool, &input.name, input.password)
        .await?
        .ok_or(ApiError::LoginFailed)?;
    Ok(Json(Session {
        token: token.reveal().to_string(),
        seconds: people::SESSION_SECONDS,
    }))
}

fn app(pool: SqlitePool) -> Router {
    Router::new()
        .route("/readings", get(get_readings).post(add_reading))
        .route("/report", get(get_report))
        .route("/login", post(login))
        .with_state(pool)
}

/// What to tell the user, and the exit code.
type Stop = (String, u8);

fn stop(error: &StoreError) -> Stop {
    let code = match error {
        StoreError::Refused(error) => exit_code(error),
        StoreError::Database(_) | StoreError::Damaged(_) | StoreError::Secret(_) => 1,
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

/// Make a key that is good until it is taken back, and show it once.
async fn add_key(database: &str, name: &str, may_write: bool) -> Result<(), StoreError> {
    let pool = store::open(database).await?;
    let caller = Caller {
        name: name.to_string(),
        may_write,
    };
    let token = keys::give(&pool, &caller, None).await?;
    println!("{}", token.reveal());
    eprintln!("Keep it now: it is not stored and cannot be shown again.");
    Ok(())
}

async fn take_back(database: &str, name: &str) -> Result<(), StoreError> {
    let pool = store::open(database).await?;
    println!("{} taken back", keys::take_back(&pool, name).await?);
    Ok(())
}

/// The password comes from the input and not from the command, which the shell would remember.
async fn add_person(database: &str, name: &str) -> Result<(), Stop> {
    eprintln!("password for {name}:");
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|error| (format!("cannot read the password: {error}"), 1))?;
    let password = line.trim_end_matches(['\r', '\n']);
    if password.chars().count() < people::SHORTEST {
        let message = format!("a password needs at least {} characters", people::SHORTEST);
        return Err((message, 2));
    }
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    people::add(&pool, name, password)
        .await
        .map_err(|error| stop(&error))?;
    println!("{name} may log in");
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
        [database, "add-key", name, how @ ("read" | "write")] => {
            add_key(database, name, how == "write")
                .await
                .map_err(|error| stop(&error))
        }
        [database, "take-back", name] => take_back(database, name)
            .await
            .map_err(|error| stop(&error)),
        [database, "add-person", name] => add_person(database, name).await,
        [database, "serve"] => serve(database).await,
        _ => {
            let commands = "import <file> | add-key <name> read|write | take-back <name> | add-person <name> | serve";
            Err((format!("usage: <database> {commands}"), 2))
        }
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
    use axum::http::{Request, header};
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    use super::keys::{Caller, Token, check, give, now, take_back};
    use super::store::open;
    use super::{app, people};

    const PASSWORD: &str = "correct horse battery";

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
        let file = std::env::temp_dir().join(format!("auth-{}-{name}.db", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let pool = open(&file.to_string_lossy()).await.expect("a new database");
        Database { file, pool }
    }

    fn caller(name: &str, may_write: bool) -> Caller {
        Caller {
            name: name.to_string(),
            may_write,
        }
    }

    async fn send(pool: &SqlitePool, request: Request<Body>) -> (u16, String) {
        let response = app(pool.clone()).oneshot(request).await.expect("an answer");
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), 10_000)
            .await
            .expect("a short body");
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    fn request(method: &str, path: &str, key: Option<&str>, body: &str) -> Request<Body> {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(key) = key {
            request = request.header(header::AUTHORIZATION, format!("Bearer {key}"));
        }
        request
            .body(Body::from(body.to_string()))
            .expect("a request")
    }

    const READING: &str = r#"{"day":"2026-05-31","value":60}"#;

    #[tokio::test]
    async fn no_route_answers_without_a_key() {
        let db = database("no-key").await;
        for (method, path) in [
            ("GET", "/readings"),
            ("POST", "/readings"),
            ("GET", "/report"),
        ] {
            for key in [None, Some("mb_guess"), Some("")] {
                let (status, body) = send(&db.pool, request(method, path, key, READING)).await;
                assert_eq!(status, 401, "{method} {path} with {key:?}: {body}");
            }
        }
    }

    #[tokio::test]
    async fn a_valid_key_under_another_scheme_is_refused() {
        let db = database("scheme").await;
        let key = give(&db.pool, &caller("phone", true), None).await.unwrap();
        let basic = format!("Basic {}", key.reveal());
        assert!(Token::from_header("Bearer").is_none());
        assert!(Token::from_header(&basic).is_none());
        let mut get = request("GET", "/readings", None, "");
        let value = basic.parse().expect("a header value");
        get.headers_mut().insert(header::AUTHORIZATION, value);
        assert_eq!(send(&db.pool, get).await.0, 401);
    }

    #[tokio::test]
    async fn a_reading_key_cannot_write() {
        let db = database("read-only").await;
        let reader = give(&db.pool, &caller("display", false), None)
            .await
            .unwrap();
        let writer = give(&db.pool, &caller("phone", true), None).await.unwrap();
        let post = |key: &Token| request("POST", "/readings", Some(key.reveal()), READING);
        assert_eq!(send(&db.pool, post(&reader)).await.0, 403);
        assert_eq!(send(&db.pool, post(&writer)).await.0, 201);
        let get = request("GET", "/readings", Some(reader.reveal()), "");
        assert_eq!(send(&db.pool, get).await.0, 200);
    }

    #[tokio::test]
    async fn a_key_ends_when_it_is_old_or_taken_back() {
        let db = database("end").await;
        let phone = caller("phone", true);
        let old = give(&db.pool, &phone, Some(now() - 1)).await.unwrap();
        let good = give(&db.pool, &phone, Some(now() + 60)).await.unwrap();
        assert_eq!(check(&db.pool, &old).await.unwrap(), None);
        assert_eq!(check(&db.pool, &good).await.unwrap(), Some(phone));
        assert_eq!(take_back(&db.pool, "phone").await.unwrap(), 2);
        assert_eq!(check(&db.pool, &good).await.unwrap(), None);
    }

    #[tokio::test]
    async fn the_secrets_are_not_in_the_database() {
        let db = database("secrets").await;
        let token = give(&db.pool, &caller("phone", true), None).await.unwrap();
        people::add(&db.pool, "ada", PASSWORD).await.unwrap();
        // Everything has to be in this one file before we look into it.
        db.pool.close().await;
        let bytes = std::fs::read(&db.file).unwrap();
        for secret in [token.reveal(), PASSWORD] {
            let found = bytes
                .windows(secret.len())
                .any(|part| part == secret.as_bytes());
            assert!(!found, "a secret is in the file");
        }
        assert_eq!(format!("{token:?}"), "Token(hidden)");
    }

    #[tokio::test]
    async fn a_login_gives_a_key_and_a_failure_does_not_say_why() {
        let db = database("login").await;
        people::add(&db.pool, "ada", PASSWORD).await.unwrap();
        let login = |name: &str, password: &str| {
            let body = format!(r#"{{"name":"{name}","password":"{password}"}}"#);
            request("POST", "/login", None, &body)
        };
        let wrong_password = send(&db.pool, login("ada", "wrong horse battery")).await;
        let wrong_name = send(&db.pool, login("alan", PASSWORD)).await;
        assert_eq!(wrong_password.0, 401);
        assert_eq!(wrong_password, wrong_name);

        let (status, body) = send(&db.pool, login("ada", PASSWORD)).await;
        assert_eq!(status, 200);
        let token = body.split('"').nth(3).expect("a token");
        let get = || request("GET", "/report", Some(token), "");
        assert_eq!(send(&db.pool, get()).await.0, 200);

        // A new password ends the old logins.
        people::add(&db.pool, "ada", "another good password")
            .await
            .unwrap();
        assert_eq!(send(&db.pool, get()).await.0, 401);
    }

    #[tokio::test]
    async fn a_database_or_hash_failure_is_not_explained_to_the_client() {
        let db = database("store-failure").await;
        let reader = give(&db.pool, &caller("display", false), None)
            .await
            .unwrap();
        let failed = (500, "the server failed, see its log".to_string());

        sqlx::query("DROP TABLE readings")
            .execute(&db.pool)
            .await
            .unwrap();
        let get = request("GET", "/readings", Some(reader.reveal()), "");
        assert_eq!(send(&db.pool, get).await, failed);

        sqlx::query("INSERT INTO people (name, password_hash) VALUES ('ada', 'not-a-hash')")
            .execute(&db.pool)
            .await
            .unwrap();
        let body = format!(r#"{{"name":"ada","password":"{PASSWORD}"}}"#);
        let login = request("POST", "/login", None, &body);
        assert_eq!(send(&db.pool, login).await, failed);

        // The key cannot be looked up: that is our fault, not a bad key.
        sqlx::query("DROP TABLE keys")
            .execute(&db.pool)
            .await
            .unwrap();
        let get = request("GET", "/readings", Some(reader.reveal()), "");
        assert_eq!(send(&db.pool, get).await, failed);
    }

    #[tokio::test]
    async fn a_rule_breaking_reading_returns_409() {
        let db = database("refused").await;
        let writer = give(&db.pool, &caller("phone", true), None).await.unwrap();
        let post = |body: &str| request("POST", "/readings", Some(writer.reveal()), body);
        assert_eq!(send(&db.pool, post(READING)).await.0, 201);
        let smaller = r#"{"day":"2026-06-01","value":50}"#;
        let answer = send(&db.pool, post(smaller)).await;
        assert_eq!(answer.0, 409);
        assert_eq!(answer.1, "not added: the last value is already 60");
    }

    #[tokio::test]
    async fn a_day_that_does_not_exist_returns_422() {
        let db = database("not-a-day").await;
        let writer = give(&db.pool, &caller("phone", true), None).await.unwrap();
        let body = r#"{"day":"2026-02-30","value":60}"#;
        let post = request("POST", "/readings", Some(writer.reveal()), body);
        let answer = send(&db.pool, post).await;
        assert_eq!(answer.0, 422);
        assert_eq!(
            answer.1,
            "`2026-02-30` is not a day, write it as 2026-03-31"
        );
    }
}
