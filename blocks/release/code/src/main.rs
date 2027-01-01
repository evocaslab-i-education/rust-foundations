//! Release 2 of a small readings store: a new column, backups, and a way back.
//!
//! Run it with `cargo run -p release -- <database> add <day> <value> [note] | list | backup <file> | check`.

use std::env;
use std::process::ExitCode;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

/// Open the database file, make it if it is missing, and bring its tables up to date.
async fn open(path: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    let mut migrator = sqlx::migrate!("./migrations");
    // A newer release may have been here. Its migrations only add, so this program can still work.
    migrator.set_ignore_missing(true);
    migrator.run(&pool).await?;
    Ok(pool)
}

/// Write a copy of the database into a new file, also while others are using it.
/// It does not call `open`: a backup has to show what was there, before any migration.
async fn backup(path: &str, file: &str) -> Result<(), sqlx::Error> {
    let pool = SqlitePool::connect_with(SqliteConnectOptions::new().filename(path)).await?;
    sqlx::query("VACUUM INTO ?")
        .bind(file)
        .execute(&pool)
        .await?;
    Ok(())
}

/// Is this file a sound database? Returns how many readings are in it.
async fn check(file: &str) -> Result<i64, sqlx::Error> {
    let options = SqliteConnectOptions::new().filename(file).read_only(true);
    let pool = SqlitePool::connect_with(options).await?;
    let verdict: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&pool)
        .await?;
    if verdict != "ok" {
        return Err(sqlx::Error::Protocol(verdict));
    }
    sqlx::query_scalar("SELECT count(*) FROM readings")
        .fetch_one(&pool)
        .await
}

async fn add(
    pool: &SqlitePool,
    day: &str,
    value: u32,
    note: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO readings (day, value, note) VALUES (?, ?, ?)")
        .bind(day)
        .bind(value)
        .bind(note)
        .execute(pool)
        .await?;
    Ok(())
}

async fn list(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String, u32, Option<String>)> =
        sqlx::query_as("SELECT day, value, note FROM readings ORDER BY day")
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(day, value, note)| match note {
            Some(note) => format!("{day} {value} ({note})"),
            None => format!("{day} {value}"),
        })
        .collect())
}

async fn run(args: &[&str]) -> Result<Vec<String>, String> {
    let failed = |error: sqlx::Error| error.to_string();
    match args {
        [file, "check"] => {
            let count = check(file).await.map_err(failed)?;
            Ok(vec![format!("sound, {count} readings")])
        }
        [path, "add", day, value, note @ ..] if note.len() <= 1 => {
            let value = value
                .parse()
                .map_err(|_| format!("`{value}` is not a number"))?;
            let pool = open(path).await.map_err(failed)?;
            add(&pool, day, value, note.first().copied())
                .await
                .map_err(failed)?;
            Ok(Vec::new())
        }
        [path, "list"] => list(&open(path).await.map_err(failed)?)
            .await
            .map_err(failed),
        [path, "backup", file] => {
            backup(path, file).await.map_err(failed)?;
            Ok(vec![format!("written to {file}")])
        }
        _ => Err(
            "usage: <database> add <day> <value> [note] | list | backup <file> | check".to_string(),
        ),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args).await {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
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
    use std::path::PathBuf;

    use sqlx::SqlitePool;
    use sqlx::migrate::MigrateError;
    use sqlx::sqlite::SqliteConnectOptions;

    use super::{add, backup, check, list, open, run};

    /// A folder that is removed at the end of the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let path = std::env::temp_dir().join(format!("release-{}-{name}", std::process::id()));
            fs::create_dir_all(&path).expect("a folder");
            Folder(path)
        }

        fn file(&self, name: &str) -> String {
            self.0.join(name).to_string_lossy().into_owned()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            // Best effort: leftovers in the temporary folder do not matter.
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// What release 1 does when it writes.
    async fn old_add(pool: &SqlitePool, day: &str, value: u32) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO readings (day, value) VALUES (?, ?)")
            .bind(day)
            .bind(value)
            .execute(pool)
            .await?;
        Ok(())
    }

    #[tokio::test]
    async fn the_old_release_can_write_after_the_migration() {
        let folder = Folder::new("old-writes");
        let pool = open(&folder.file("a.db")).await.expect("open");
        old_add(&pool, "2026-01-04", 1200).await.expect("old");
        add(&pool, "2026-01-18", 1262, Some("cold week"))
            .await
            .expect("new");
        assert_eq!(
            list(&pool).await.expect("list"),
            ["2026-01-04 1200", "2026-01-18 1262 (cold week)"]
        );
    }

    #[tokio::test]
    async fn a_note_without_quotes_is_refused_not_cut() {
        let folder = Folder::new("two-words");
        let path = folder.file("a.db");
        let answer = run(&[&path, "add", "2026-01-18", "1262", "cold", "week"]).await;
        assert!(answer.is_err_and(|message| message.starts_with("usage:")));
    }

    #[tokio::test]
    async fn a_backup_holds_what_was_there_and_nothing_later() {
        let folder = Folder::new("backup");
        let path = folder.file("a.db");
        let pool = open(&path).await.expect("open");
        add(&pool, "2026-01-04", 1200, None).await.expect("add");
        let copy = folder.file("copy.db");
        backup(&path, &copy).await.expect("backup");
        add(&pool, "2026-01-18", 1262, None).await.expect("add");
        assert_eq!(check(&copy).await.expect("sound"), 1);
        // An existing backup is never overwritten.
        assert!(backup(&path, &copy).await.is_err());
    }

    #[tokio::test]
    async fn a_backup_changes_nothing() {
        let folder = Folder::new("untouched");
        let path = folder.file("old.db");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true);
        let old = SqlitePool::connect_with(options).await.expect("open");
        sqlx::migrate!("./examples/old/migrations")
            .run(&old)
            .await
            .expect("release 1");
        let copy = folder.file("copy.db");
        backup(&path, &copy).await.expect("backup");
        for file in [&path, &copy] {
            let pool = SqlitePool::connect(file).await.expect("open");
            let version: i64 = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
                .fetch_one(&pool)
                .await
                .expect("a version");
            assert_eq!(version, 1, "{file}");
        }
    }

    #[tokio::test]
    async fn a_damaged_or_missing_file_is_not_a_backup() {
        let folder = Folder::new("damaged");
        let file = folder.file("bad.db");
        fs::write(&file, "this is not a database, it only looks like a file").expect("write");
        assert!(check(&file).await.is_err());
        assert!(check(&folder.file("nothing.db")).await.is_err());
    }

    #[tokio::test]
    async fn a_sound_database_without_readings_is_not_a_backup() {
        let folder = Folder::new("no-readings");
        let empty = folder.file("empty.db");
        fs::write(&empty, "").expect("write");
        let other = folder.file("other.db");
        let options = SqliteConnectOptions::new()
            .filename(&other)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await.expect("open");
        sqlx::query("CREATE TABLE notes (text TEXT)")
            .execute(&pool)
            .await
            .expect("a table");
        pool.close().await;
        for file in [empty, other] {
            let result = check(&file).await;
            assert!(matches!(result, Err(sqlx::Error::Database(_))), "{file}");
        }
    }

    #[tokio::test]
    async fn a_corrupt_sqlite_database_fails_integrity_check() {
        let folder = Folder::new("corrupt");
        let path = folder.file("a.db");
        let pool = open(&path).await.expect("open");
        add(&pool, "2099-01-04", 1200, None).await.expect("add");
        let copy = folder.file("copy.db");
        backup(&path, &copy).await.expect("backup");
        let mut bytes = fs::read(&copy).expect("read");
        let day: &[u8] = b"2099-01-04";
        let pos = bytes
            .windows(day.len())
            .position(|part| part == day)
            .expect("the reading in the file");
        bytes[pos + day.len() - 1] = b'5';
        fs::write(&copy, bytes).expect("write");
        let result = check(&copy).await;
        assert!(matches!(result, Err(sqlx::Error::Protocol(_))));
    }

    #[tokio::test]
    async fn a_changed_migration_is_refused() {
        let folder = Folder::new("checksum");
        let path = folder.file("a.db");
        let pool = open(&path).await.expect("open");
        // As if the file of the first migration was edited after it had run here.
        sqlx::query("UPDATE _sqlx_migrations SET checksum = x'00' WHERE version = 1")
            .execute(&pool)
            .await
            .expect("another checksum");
        pool.close().await;
        let answer = open(&path).await;
        assert!(matches!(
            answer,
            Err(sqlx::Error::Migrate(error))
                if matches!(*error, MigrateError::VersionMismatch(1))
        ));
    }

    #[tokio::test]
    async fn a_newer_release_was_here() {
        let folder = Folder::new("newer");
        let path = folder.file("a.db");
        let pool = open(&path).await.expect("open");
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (99, 'from the future', TRUE, x'00', 0)",
        )
        .execute(&pool)
        .await
        .expect("a newer migration");
        pool.close().await;
        assert!(open(&path).await.is_ok());
    }

    #[tokio::test]
    async fn a_backup_of_a_missing_database_fails_and_creates_nothing() {
        let folder = Folder::new("missing");
        let missing = folder.file("missing.db");
        let copy = folder.file("copy.db");
        assert!(backup(&missing, &copy).await.is_err());
        assert!(!std::path::Path::new(&missing).exists());
        assert!(!std::path::Path::new(&copy).exists());
    }
}
