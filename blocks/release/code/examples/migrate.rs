//! Who changes the tables: a step of the release does, a starting program only looks.
//!
//! Run it with `cargo run -p release --example migrate -- <database> migrate | start`.

use std::env;
use std::process::ExitCode;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

/// The step of a release. Run it once, before the new copies start.
async fn migrate(path: &str) -> Result<(), sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator.run(&pool).await?;
    Ok(())
}

/// The migrations that this program needs and the database has not seen. It changes nothing.
async fn missing(path: &str) -> Result<Vec<i64>, sqlx::Error> {
    let options = SqliteConnectOptions::new().filename(path).read_only(true);
    let pool = SqlitePool::connect_with(options).await?;
    let has_history: bool = sqlx::query_scalar(
        "SELECT count(*) > 0 FROM sqlite_master WHERE name = '_sqlx_migrations'",
    )
    .fetch_one(&pool)
    .await?;
    let applied: Vec<i64> = if has_history {
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success")
            .fetch_all(&pool)
            .await?
    } else {
        Vec::new()
    };
    Ok(sqlx::migrate!("./migrations")
        .iter()
        .map(|migration| migration.version)
        .filter(|version| !applied.contains(version))
        .collect())
}

async fn run(args: &[&str]) -> Result<String, String> {
    let failed = |error: sqlx::Error| error.to_string();
    match args {
        [path, "migrate"] => {
            migrate(path).await.map_err(failed)?;
            Ok("the tables are up to date".to_string())
        }
        [path, "start"] => {
            let missing = missing(path).await.map_err(failed)?;
            if missing.is_empty() {
                Ok("starting".to_string())
            } else {
                Err(format!(
                    "the database lacks migrations {missing:?}: run `migrate` first"
                ))
            }
        }
        _ => Err("usage: <database> migrate | start".to_string()),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args).await {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use sqlx::SqlitePool;
    use sqlx::sqlite::SqliteConnectOptions;

    use super::{missing, run};

    #[tokio::test]
    async fn the_service_starts_only_after_the_release_step() {
        let file = std::env::temp_dir().join(format!("migrate-{}.db", std::process::id()));
        let path = file.to_string_lossy().into_owned();
        // A database of release 1: the first table and no more.
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await.expect("open");
        sqlx::migrate!("./examples/old/migrations")
            .run(&pool)
            .await
            .expect("release 1");
        pool.close().await;

        assert_eq!(missing(&path).await.expect("a look"), [2]);
        assert!(run(&[&path, "start"]).await.is_err());
        // Looking changed nothing.
        assert_eq!(missing(&path).await.expect("a look"), [2]);
        assert!(run(&[&path, "migrate"]).await.is_ok());
        assert!(run(&[&path, "start"]).await.is_ok());
        let _ = fs::remove_file(&file);
    }
}
