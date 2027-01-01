# Выпуск без страха

> **Сначала нужно:** Сервис для реальных пользователей.

Ваш сервис работает, и люди уже доверили ему свои данные. Теперь у вас есть версия получше. Запустить её — одна команда.
А если она плохая? Программу заменить легко. Данные — нет.

**Коротко:** сделайте резервную копию и проверьте её, таблицы меняйте, только добавляя, а путь назад испытайте *до*
того, как он понадобится.

**Новое здесь:** `VACUUM INTO`, проверка резервной копии, вторая миграция, два выпуска на одной базе.

Этот блок необязательный. Возьмитесь за него, прежде чем менять таблицы сервиса, которым пользуются другие. *Выпуск*
(release) здесь — это версия, которую вы отдаёте людям, а не `--release` в Cargo.

## 1. Запустите

Пример — небольшое хранилище показаний счётчика в двух выпусках. Выпуск 1 — это `old`, старый. Выпуск 2 умеет ещё и
хранить заметку. Оба работают с файлом `store.db`:

```bash
cargo run -q -p release --example old -- store.db 2026-01-04 1200
cargo run -q -p release --example old -- store.db 2026-01-18 1262
```

```text
release 1: 1 readings
release 1: 2 readings
```

Теперь переходим на выпуск 2, но сначала резервная копия:

```bash
cargo run -q -p release -- store.db backup before.db
cargo run -q -p release -- before.db check
cargo run -q -p release -- store.db add 2026-02-01 1330 "cold week"
cargo run -q -p release -- store.db list
```

```text
written to before.db
sound, 2 readings
2026-01-04 1200
2026-01-18 1262
2026-02-01 1330 (cold week)
```

## 2. Предскажите

Выпуск 2 оказался плохим, и вы хотите вернуть выпуск 1.

1. Что скажет выпуск 1, если сейчас запустить его с `store.db`?
2. А если положить `before.db` на место `store.db`: чего тогда не будет хватать?

Первое попробуйте:

```bash
cargo run -q -p release --example old -- store.db
```

<details>
<summary>Ответы</summary>

1. `Error: Migrate(VersionMissing(2))`. База уже видела миграцию, которой выпуск 1 не знает, поэтому он отказывается
   запускаться. Путь назад закрыт, и никто этого не заметил, пока он не понадобился.
2. Показания за 1 февраля. Резервная копия возвращает состояние *на то время*. Всё, что записали позже, потеряно.

</details>

Прежде чем идти дальше, удалите оба файла: `store.db` и `before.db`.

## 3. Соберите

Вы напишете оба выпуска и откроете путь назад. Для этого — отдельный пакет:

```bash
cargo new store
cd store
cargo add sqlx@0.9.1 --no-default-features --features macros,migrate,runtime-tokio,sqlite
cargo add tokio@1.54.2 --no-default-features --features macros,rt-multi-thread
```

### Шаг 1: выпуск 1

Таблица, в `migrations/0001_readings.sql`:

```sql
CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0)
);
```

`build.rs` рядом с `Cargo.toml`, как в вашем сервере:

```rust
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

И `src/main.rs`:

```rust
use std::env;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

async fn open(path: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!("./migrations")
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
```

Соберите его и сохраните готовую программу под другим именем. Она будет играть выпуск, который уже у людей:

```bash
cargo build
cp target/debug/store old-store
./old-store my.db 2026-01-04 1200
./old-store my.db 2026-01-18 1262
```

### Шаг 2: резервная копия и взгляд в неё

Теперь `src/main.rs` становится выпуском 2. Всё, что дальше, заменяет написанное раньше. Сначала начало файла и копия:

```rust
use std::env;
use std::process::ExitCode;

use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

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
```

Почему бы просто не скопировать файл? Именно в этот момент кто-то может писать, и копия выйдет наполовину старой,
наполовину новой. `VACUUM INTO` просит копию у самой базы и получает одно согласованное состояние. Если целевой файл уже
есть и в нём что-то записано, команда завершится ошибкой: ни одна копия не будет перезаписана случайно.

Копия, которую никто не открывал, — это только надежда:

```rust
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
```

`PRAGMA integrity_check` заставляет SQLite просмотреть весь файл. А количество показаний говорит, что это не исправная,
но *пустая* база. `read_only` гарантирует, что проверка ничего не изменит.

### Шаг 3: изменение, которое только добавляет

Вторая миграция, `migrations/0002_note.sql`:

```sql
ALTER TABLE readings ADD COLUMN note TEXT;
```

Выпуск 1 пишет строки без заметки. Их по-прежнему принимают, потому что новый столбец может быть пустым. Таково правило
для таблиц, с которыми работают два выпуска: **добавляйте и ничего не забирайте**. С `NOT NULL` столбцу понадобился бы
ещё и `DEFAULT`.

```rust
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
```

### Шаг 4: оставьте путь назад открытым

```rust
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
```

`set_ignore_missing(true)` говорит: если база видела миграции, которых я не знаю, всё равно работай дальше. Это
правильно, только пока все миграции лишь добавляют.

Но посмотрите, кому нужна эта строка: *старому* выпуску. Она должна быть там ещё до появления нового. Поэтому добавьте
эти три строки и в выпуск 1. В вашем пакете это значит: вернитесь к `main.rs` из шага 1, на минуту уберите
`0002_note.sql` из папки, измените `open`, соберите и снова скопируйте программу в `old-store`. Затем верните код выпуска 2 в `src/main.rs`, а
`0002_note.sql` — в папку.

### Шаг 5: команды

```rust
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
```

### Шаг 6: отрепетируйте выпуск

```bash
cargo build
target/debug/store my.db backup before.db
target/debug/store before.db check
target/debug/store my.db add 2026-02-01 1330 "cold week"
./old-store my.db 2026-02-15 1385
target/debug/store my.db list
```

```text
written to before.db
sound, 2 readings
release 1: 4 readings
2026-01-04 1200
2026-01-18 1262
2026-02-01 1330 (cold week)
2026-02-15 1385
```

Старый выпуск работает с новой таблицей, и ничего не потеряно. Это и есть ваш путь назад: **старая программа и база
такая, как есть**. Резервная копия — для другого случая, когда испорчены сами данные.

[Какой путь назад?](pictures.yaml#way-back)

> Вы переезжаете. Ключи от старой квартиры оставляете у себя, пока не пройдёт первая ночь в новой, а шкафы
> фотографируете, прежде чем кто-то начнёт паковать. Где сравнение не работает: вещи можно перенести назад. А того, что
> записали после копии, с фотографии не достать.

## 4. Сломайте

**Заберите что-нибудь.** Вы решаете, что `value` — неудачное имя, и пишете `migrations/0003_units.sql`:

```sql
ALTER TABLE readings RENAME COLUMN value TO units;
```

Сначала сделайте копию, `target/debug/store my.db backup before3.db`, а потом `cargo build`. Теперь запустите оба:

```text
$ target/debug/store my.db list
error: error returned from database: (code: 1) no such column: value
$ ./old-store my.db 2026-03-01 1437
Error: Database(SqliteError { code: 1, message: "table readings has no column named value" })
```

Новый выпуск вы могли бы починить. Старый уже у людей, его не починишь. Одна строка закрыла путь назад. Теперь поможет
только копия. Удалите `0003_units.sql`, положите `before3.db` на место `my.db` и соберите снова.

А если столбцу действительно нужно новое имя? Тогда за несколько выпусков: добавить новый столбец, писать в оба, читать
из нового, а старый убрать, когда ни один старый выпуск уже не работает.

**Испортите копию.** Запишите несколько слов в файл `bad.db` и проверьте его:

```text
error: error returned from database: (code: 26) file is not a database
```

## Кто меняет таблицы

Каждая программа здесь вызывает `migrate`, когда открывает базу данных. Для одной копии на одной машине это нормально.
Для нескольких копий, которые стартуют вместе, — нет: каждая видит, что шага 2 не хватает, и каждая пытается его
сделать. Одна из них терпит неудачу и не стартует. Для PostgreSQL и MySQL `sqlx` берёт от этого блокировку, для SQLite —
нет. К тому же долгая миграция задерживает каждый старт, а неудачная выглядит как сломанная программа.

Поэтому в сервисе изменение таблиц — это **шаг выпуска**: одна команда, которую запускают один раз, после копии и перед
новыми копиями программы. Программа при старте только смотрит и останавливается с понятным сообщением, когда таблицы
слишком старые:

```rust
/// Миграции, которые нужны этой программе, а база данных их не видела. Ничего не меняет.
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
```

Команды `migrate` и `start` — в [`code/examples/migrate.rs`](code/examples/migrate.rs):

```bash
cargo run -q -p release --example old -- tables.db 2026-01-04 1200
cargo run -q -p release --example migrate -- tables.db start
cargo run -q -p release --example migrate -- tables.db migrate
cargo run -q -p release --example migrate -- tables.db start
```

```text
release 1: 1 readings
error: the database lacks migrations [2]: run `migrate` first
the tables are up to date
starting
```

Потом удалите `tables.db`.

## Короткие правила

- Порядок выпуска: тесты, копия, проверка копии, миграция, запуск, наблюдение, а при первом плохом признаке — назад.
- **Что такое плохой признак, решите до выпуска.** После него все только надеются.
- Миграция добавляет. Забирают в одном из следующих выпусков.
- Путь назад — это старая программа. Копия — для испорченных данных, и стоит она всего, что записали после неё.
- Копия чего-то стоит, только когда вы её открывали. Одну держите и на другой машине.

## 5. Ваша очередь

Пять задач в [`code/src/lib.rs`](code/src/lib.rs): переживёт ли старый выпуск миграцию, был ли здесь более новый выпуск,
какие копии можно удалить, пора ли возвращаться назад и чего не хватает в копии.

```bash
cargo test -p release -- --ignored
```

Потом добавьте команду `backup` в собственный сервис и так же отрепетируйте его следующий выпуск. Застряли? Есть
[подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- Переименование шаг за шагом называется *expand and contract* («расширить и сузить») или *parallel change*.
- Если сервис в контейнере, старый выпуск — это старый образ. Сохраните его и запишите его отпечаток.
- Несколько серверов на одной базе обновляют по очереди. Тогда два выпуска работают одновременно, даже когда всё в
  порядке, и правило «только добавлять» нужно уже не только на случай беды.
