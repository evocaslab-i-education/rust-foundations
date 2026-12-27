//! The readings in a database.

use std::fmt;

use auth::meterbook::day::Day;
use auth::meterbook::{AppError, Kind, Reading, check_next, describe};
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection};
use sqlx::{FromRow, SqlitePool};

/// Why the store did not do what it was asked.
#[derive(Debug)]
pub enum StoreError {
    /// The rules of the meter say no.
    Refused(AppError),
    /// The database failed.
    Database(sqlx::Error),
    /// A row that this program would never write.
    Damaged(String),
    /// No random numbers, or a password hash that cannot be read.
    Secret(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Refused(error) => write!(f, "{}", describe(error)),
            StoreError::Database(error) => write!(f, "the database failed: {error}"),
            StoreError::Damaged(text) => write!(f, "the database holds `{text}`, not a day"),
            StoreError::Secret(text) => write!(f, "a secret failed: {text}"),
        }
    }
}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self {
        StoreError::Database(error)
    }
}

impl From<AppError> for StoreError {
    fn from(error: AppError) -> Self {
        StoreError::Refused(error)
    }
}

/// What happened to a reading.
#[derive(Debug, PartialEq)]
pub enum Stored {
    Added,
    AlreadyThere,
}

/// A row of the table, as the database gives it.
#[derive(FromRow)]
struct Row {
    day: String,
    value: u32,
    new_meter: bool,
}

impl Row {
    /// The database is outside too: its text becomes a day only after the check.
    fn into_reading(self) -> Result<Reading, StoreError> {
        let Some(day) = Day::parse(&self.day) else {
            return Err(StoreError::Damaged(self.day));
        };
        let kind = if self.new_meter {
            Kind::NewMeter
        } else {
            Kind::Ordinary
        };
        Ok(Reading {
            day,
            value: self.value,
            kind,
        })
    }
}

/// Open the database file, make it if it is missing, and bring its tables up to date.
pub async fn open(path: &str) -> Result<SqlitePool, StoreError> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(sqlx::Error::from)?;
    Ok(pool)
}

/// All readings, the oldest first.
pub async fn all(pool: &SqlitePool) -> Result<Vec<Reading>, StoreError> {
    let rows: Vec<Row> = sqlx::query_as("SELECT day, value, new_meter FROM readings ORDER BY day")
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(Row::into_reading).collect()
}

/// Store one reading. The same reading again changes nothing.
pub async fn put(pool: &SqlitePool, reading: &Reading) -> Result<Stored, StoreError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let stored = put_one(&mut tx, reading).await?;
    tx.commit().await?;
    Ok(stored)
}

/// Store all `readings` or none of them. Returns how many are new.
pub async fn import(pool: &SqlitePool, readings: &[Reading]) -> Result<usize, StoreError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let mut added = 0;
    for reading in readings {
        if put_one(&mut tx, reading).await? == Stored::Added {
            added += 1;
        }
    }
    tx.commit().await?;
    Ok(added)
}

async fn put_one(db: &mut SqliteConnection, reading: &Reading) -> Result<Stored, StoreError> {
    let same_day: Option<Row> =
        sqlx::query_as("SELECT day, value, new_meter FROM readings WHERE day = ?")
            .bind(reading.day.to_string())
            .fetch_optional(&mut *db)
            .await?;
    if let Some(row) = same_day
        && row.into_reading()? == *reading
    {
        return Ok(Stored::AlreadyThere);
    }
    let last: Option<Row> =
        sqlx::query_as("SELECT day, value, new_meter FROM readings ORDER BY day DESC LIMIT 1")
            .fetch_optional(&mut *db)
            .await?;
    let last = last.map(Row::into_reading).transpose()?;
    check_next(last.as_ref(), reading)?;
    sqlx::query("INSERT INTO readings (day, value, new_meter) VALUES (?, ?, ?)")
        .bind(reading.day.to_string())
        .bind(reading.value)
        .bind(reading.kind == Kind::NewMeter)
        .execute(&mut *db)
        .await?;
    Ok(Stored::Added)
}
