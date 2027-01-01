//! Tests of the exercises. They are ignored until you solve them: `cargo test -p release -- --ignored`.

use release::{Verdict, from_a_newer_release, judge, lost_days, may_go, old_release_survives};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

#[test]
#[ignore = "exercise"]
fn exercise_1_old_release_survives() {
    for good in [
        "CREATE TABLE meters (id INTEGER PRIMARY KEY NOT NULL)",
        "create index by_value on readings (value)",
        "ALTER TABLE readings ADD COLUMN note TEXT",
        "alter table readings add column source text not null default 'hand'",
    ] {
        assert!(old_release_survives(good), "{good}");
    }
    for bad in [
        "ALTER TABLE readings ADD COLUMN source TEXT NOT NULL",
        "ALTER TABLE readings DROP COLUMN note",
        "ALTER TABLE readings RENAME COLUMN value TO units",
        "drop table readings",
        "CREATE UNIQUE INDEX one_value ON readings (value)",
        "DELETE FROM readings",
    ] {
        assert!(!old_release_survives(bad), "{bad}");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_from_a_newer_release() {
    assert_eq!(from_a_newer_release(&[4, 1, 2, 3], &[1, 2]), [3, 4]);
    // The program knows more than the database: that is an ordinary update.
    assert_eq!(from_a_newer_release(&[1], &[1, 2]), Vec::<i64>::new());
    // The numbers need not follow one another.
    assert_eq!(from_a_newer_release(&[1, 5, 9], &[1, 9]), [5]);
}

#[test]
#[ignore = "exercise"]
fn exercise_3_may_go() {
    let backups = [
        "2026-03-02.db",
        "2026-01-10.db",
        "2026-02-27.db",
        "2026-01-31.db",
        "2026-03-01.db",
        "2026-02-03.db",
    ];
    assert_eq!(may_go(&backups, 2), ["2026-01-10.db", "2026-02-03.db"]);
    // A kept backup is also the newest of its month.
    assert_eq!(
        may_go(&backups, 1),
        ["2026-01-10.db", "2026-02-03.db", "2026-03-01.db"]
    );
    assert_eq!(
        may_go(&backups, 0),
        ["2026-01-10.db", "2026-02-03.db", "2026-03-01.db"]
    );
    assert_eq!(may_go(&backups, 9), Vec::<String>::new());
    // The same month of another year is another month.
    assert_eq!(
        may_go(&["2025-03-01.db", "2026-03-01.db"], 1),
        Vec::<String>::new()
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_4_judge() {
    assert_eq!(judge(false, 0, 0), Verdict::GoBack);
    assert_eq!(judge(false, 1000, 0), Verdict::GoBack);
    assert_eq!(judge(true, 0, 0), Verdict::Wait);
    assert_eq!(judge(true, 49, 49), Verdict::Wait);
    assert_eq!(judge(true, 50, 1), Verdict::Keep);
    assert_eq!(judge(true, 50, 2), Verdict::GoBack);
    // 2.5 in 100 is more than 2.
    assert_eq!(judge(true, 200, 5), Verdict::GoBack);
    assert_eq!(judge(true, 4_000_000_000, 80_000_000), Verdict::Keep);
    assert_eq!(judge(true, 4_000_000_000, 80_000_001), Verdict::GoBack);
}

/// A database in memory with these readings.
async fn database(rows: &[(&str, i64)]) -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("a database");
    sqlx::query("CREATE TABLE readings (day TEXT PRIMARY KEY NOT NULL, value INTEGER NOT NULL)")
        .execute(&pool)
        .await
        .expect("a table");
    for (day, value) in rows {
        sqlx::query("INSERT INTO readings (day, value) VALUES (?, ?)")
            .bind(day)
            .bind(value)
            .execute(&pool)
            .await
            .expect("a row");
    }
    pool
}

#[tokio::test]
#[ignore = "exercise"]
async fn exercise_5_lost_days() {
    let original = database(&[("2026-02-01", 30), ("2026-01-04", 10), ("2026-01-18", 20)]).await;
    let same = database(&[("2026-01-04", 10), ("2026-01-18", 20), ("2026-02-01", 30)]).await;
    assert_eq!(
        lost_days(&original, &same).await.expect("sound"),
        Vec::<String>::new()
    );
    // The same number of rows, and still not the same.
    let other = database(&[("2026-01-01", 5), ("2026-01-04", 10), ("2026-01-18", 21)]).await;
    assert_eq!(
        lost_days(&original, &other).await.expect("sound"),
        ["2026-01-18", "2026-02-01"]
    );
    let empty = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("a database");
    assert!(lost_days(&original, &empty).await.is_err());
}
