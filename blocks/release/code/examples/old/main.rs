//! Release 1 of the same store, as it still runs somewhere: it knows nothing of notes.
//!
//! Run it with `cargo run -p release --example old -- <database> [<day> <value>]`.

use std::env;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

async fn open(path: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!("./examples/old/migrations")
        .run(&pool)
        .await?;
    Ok(pool)
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(path) = args.first() else {
        eprintln!("usage: <database> [<day> <value>]");
        return Ok(());
    };
    let pool = open(path).await?;
    if args.len() == 3 {
        sqlx::query("INSERT INTO readings (day, value) VALUES (?, ?)")
            .bind(&args[1])
            .bind(&args[2])
            .execute(&pool)
            .await?;
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM readings")
        .fetch_one(&pool)
        .await?;
    println!("release 1: {count} readings");
    Ok(())
}
