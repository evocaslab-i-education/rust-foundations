# Бэкенд

> **Сначала нужно:** Первый веб-сервис, Идиомы и безопасность типов.

Ваш первый сервер держал показания в памяти и каждый раз переписывал весь файл. Для одного пользователя за одним столом
этого хватает. Теперь несколько клиентов пишут одновременно, сеть теряет ответы, а свет может погаснуть посреди записи.
Именно для этого существуют **базы данных**.

**Коротко:** база хранит данные и заботится о «всё или ничего»; ваш код хранит правила; один тип ошибки решает, что
увидит клиент.

**Новое здесь:** таблица и SQL, значения, переданные через `?`, миграции, транзакции, запрос, который можно безопасно
отправить дважды, `From` для ошибок.

## 1. Запустите

SQLite — это база данных в одном файле. Она работает внутри вашей программы, поэтому устанавливать ничего не нужно.
Первая сборка займёт больше времени.

```bash
mkdir -p target
cargo run -p backend -- target/readings.db import blocks/backend/code/data/readings.txt
cargo run -p backend -- target/readings.db import blocks/backend/code/data/readings.txt
```

```text
9 new, 0 already there
0 new, 9 already there
```

Второй запуск ничего не испортил. Теперь сервер:

```bash
cargo run -p backend -- target/readings.db serve
```

Во втором терминале:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

Вы получите знакомый отчёт и `(200)`. Остановите сервер клавишами Ctrl+C, запустите снова и спросите ещё раз: показания
на месте.

## 2. Предскажите

Три запроса к запущенному серверу. Какой код состояния получит каждый?

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":61}'
```

<details>
<summary>Ответы</summary>

```text
{"day":"2026-05-31","value":60,"new":false} (201)
{"day":"2026-05-31","value":60,"new":false} (200)
not added: there is already a reading of 2026-05-31 (409)
```

201: сохранено. 200: такое уже есть, всё в порядке. 409: про этот день сервер знает что-то другое.

</details>

Второй ответ важнее, чем кажется. Телефон отправляет показание, сервер его сохраняет, а ответ теряется по дороге.
Телефон об этом не знает и отправляет снова. Если повтор ничего не портит, клиент может просто пробовать, пока не придёт
ответ. Такой запрос называют **идемпотентным**.

## 3. Соберите

Продолжайте в своём `meterbook`. Командная строка остаётся как была, а рядом появляется вторая программа, `server`,
которая пользуется той же библиотекой. В папке курса библиотека называется `backend::meterbook`, у вас — `meterbook`.

```bash
cargo add axum@0.8.9 --no-default-features --features http1,json,tokio
cargo add serde@1.0.230 --features derive
cargo add tokio@1.54.2 --no-default-features --features macros,net,rt-multi-thread
cargo add sqlx@0.9.1 --no-default-features --features macros,migrate,runtime-tokio,sqlite
```

В `Cargo.toml`, под `[package]`, добавьте `default-run = "meterbook"`, если его там ещё нет. Тогда простое `cargo run`
по-прежнему будет означать командную строку.

### Шаг 1: библиотека открывает дверь

Серверу нужны показания и правило, что за чем может идти. В `lib.rs` сделайте публичными (`pub`) `Kind`, `Reading` со
всеми тремя полями, `report` и `load`. Оба типа получают ещё и `#[derive(Debug, Clone, PartialEq)]` (а `Kind` также
`Copy`).

До сих пор правило сидело внутри `add`, вместе с `Vec`. В базе никакого `Vec` нет, поэтому вынесите правило наружу:

```rust
/// May `reading` follow `last`?
///
/// # Errors
///
/// Returns why not: it is smaller, or not later.
pub fn check_next(last: Option<&Reading>, reading: &Reading) -> Result<(), AppError> {
    match last {
        Some(last) if reading.day <= last.day => Err(AppError::NotLater(last.day.clone())),
        Some(last) if use_between(last, reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => Ok(()),
    }
}

/// Put `reading` at the end of the list, if it may follow the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    check_next(readings.last(), &reading)?;
    readings.push(reading);
    Ok(())
}
```

`cargo test` по-прежнему проходит: для командной строки ничего не изменилось.

### Шаг 2: таблица

База хранит **таблицы** с постоянными столбцами. Таблицу описывают на языке баз данных, **SQL**, в файле
`migrations/0001_readings.sql` рядом с `src`:

```sql
CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0),
    new_meter BOOLEAN NOT NULL
);
```

`PRIMARY KEY` обещает, что на каждый день есть только одна строка. `CHECK` не пускает отрицательное значение. Эти
обещания база выполняет, даже если в вашем коде ошибка.

Этот файл — **миграция**: пронумерованный шаг, который обновляет таблицы. Программа носит эти файлы в себе, а база
помнит, какие из них уже выполнены. Чтобы Cargo замечал новые, положите рядом с `Cargo.toml` такой `build.rs`:

```rust
//! `sqlx::migrate!` embeds the migration files at compile time: rebuild when they change.

fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

Теперь `src/bin/server/store.rs`, единственный файл, который знает SQL. Сначала его ошибки:

```rust
use std::fmt;

use meterbook::day::Day;
use meterbook::{AppError, Kind, Reading, check_next, describe};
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
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Refused(error) => write!(f, "{}", describe(error)),
            StoreError::Database(error) => write!(f, "the database failed: {error}"),
            StoreError::Damaged(text) => write!(f, "the database holds `{text}`, not a day"),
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
```

`impl From<sqlx::Error> for StoreError` кое-чему учит `?`: когда функция возвращает `StoreError`, а база сломалась, `?`
преобразует ошибку сам. Поэтому `map_err` у каждого запроса больше не нужен.

```rust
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
```

- `FromRow` заполняет структуру из столбцов с такими же именами.
- База тоже снаружи: в файл могла писать другая программа. Поэтому текст становится `Day` только через `parse`.
- `SqlitePool` держит открытыми несколько соединений и выдаёт их на время. Клонировать его дёшево: все клоны пользуются
  одними и теми же соединениями.

### Шаг 3: всё или ничего

```rust
/// What happened to a reading.
#[derive(Debug, PartialEq)]
pub enum Stored {
    Added,
    AlreadyThere,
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
```

- **`?` в тексте SQL — это место для значения**, а заполняет его `bind`. Значение путешествует отдельно от текста.
  Никогда не вклеивайте его через `format!`: значение вроде `x' OR '1'='1` стало бы частью команды. Это
  **SQL-инъекция**.
- **Транзакция** делает из нескольких шагов один. Оставляет их только `commit`. Если функция выйдет раньше, через `?`
  или потому, что погас свет, всё от `begin` будет отменено.
- `BEGIN IMMEDIATE` сразу говорит: «я буду писать». Тогда никакой другой запрос не успеет ничего записать между нашим
  взглядом на последнее показание и нашим `INSERT`. Что бывает без этого, увидите ниже.
- `fetch_all`, `fetch_optional` и `fetch_one` говорят, сколько строк вы ожидаете.
- `transpose` делает из `Option<Result<..>>` тип `Result<Option<..>>`, чтобы можно было поставить `?`.

`src/bin/server/main.rs` начинается с одной команды:

```rust
mod store;

use std::env;
use std::process::ExitCode;

use meterbook::{exit_code, load};

use store::StoreError;
```

```rust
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
```

```rust
async fn run(args: &[String]) -> Result<(), Stop> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [database, "import", file] => import(database, file).await.map_err(|error| stop(&error)),
        _ => Err(("usage: <database> import <file>".to_string(), 2)),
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
```

```bash
cargo run --bin server -- readings.db import readings.txt
```

```text
9 new, 0 already there
```

(Число, конечно, зависит от вашего файла.) Компилятор предупреждает, что `all` и `put` ещё никто не вызывает. Это
сделает следующий шаг.

### Шаг 4: маршруты

```rust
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
```

Один тип на все способы, которыми запрос может не удаться, и одно место, где он становится ответом:

```rust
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
```

`IntoResponse` — трейт, которого axum требует от всего, что возвращает обработчик. Теперь он есть у `ApiError`, поэтому
обработчики могут возвращать `Result` и пользоваться `?`. **Что именно сломалось в базе, идёт в журнал.** Клиент
получает простое предложение, потому что такие тексты рассказывают чужим людям, как называются ваши таблицы.

```rust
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
```

Сравните со своим первым сервером: `Arc<Mutex<...>>` больше нет. Общее у запросов теперь — база, и она даёт им писать по
очереди.

```rust
async fn serve(database: &str) -> Result<(), Stop> {
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    let failed = |error| (format!("cannot serve: {error}"), 1);
    let listener = TcpListener::bind("127.0.0.1:3000").await.map_err(failed)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(pool)).await.map_err(failed)
}
```

В `run` добавьте ветку:

```rust
        [database, "serve"] => serve(database).await,
```

а строка с подсказкой пусть говорит `import <file> | serve`. Начало файла теперь такое:

```rust
mod store;

use std::env;
use std::process::ExitCode;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use meterbook::day::Day;
use meterbook::{Kind, Reading, describe, exit_code, load, report};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::net::TcpListener;

use store::{StoreError, Stored};
```

[Кто отвечает на запрос и с каким кодом](pictures.yaml#request)

> Нотариус вносит продажу дома в реестр, только когда подписали все; если кто-то ушёл, лист рвут, и ничего не произошло.
> Это транзакция. А если вы придёте с той же бумагой второй раз, нотариус скажет: «это уже есть в реестре». Где
> сравнение не работает: нотариус заметит, если что-то странно. База проверяет только то, что вы записали в таблице и в
> своём коде.

## 4. Сломайте

**Уберите `IMMEDIATE`.** В `put` напишите `pool.begin()` вместо `pool.begin_with("BEGIN IMMEDIATE")`. Пока запросы идут
по одному, всё как будто работает. Тест `many_clients_at_once_do_not_break_the_rules` в
[`code/src/main.rs`](code/src/main.rs) отправляет 28 запросов одновременно, и тогда на некоторые сервер отвечает 500:

```text
error: the database failed: error returned from database: (code: 5) database is locked
```

Две транзакции уже прочитали данные, и теперь обе хотят писать. Каждой пришлось бы ждать, пока закончит другая, поэтому
одной из них SQLite отказывает. Пробуя руками, такую ошибку не найти.

**Измените миграцию, которая уже выполнена.** В `0001_readings.sql` переименуйте `value` в `units` и запустите
программу:

```text
error: the database failed: migration 1 was previously applied but has been modified
```

И хорошо: иначе ваша база и новая различались бы, и никто бы об этом не знал. Верните как было. Изменение таблиц — это
всегда **новый** файл, `0002_...sql`.

**Соберите SQL через `format!`.** sqlx принимает только текст, который стоит в вашем коде:

```text
error[E0277]: dynamic SQL strings should be audited for possible injections
```

## Короткие правила

- Значения попадают в SQL через `bind`, всегда.
- Шаги, которые должны произойти вместе, кладите в одну транзакцию. Если сначала читаете, а потом пишете:
  `BEGIN IMMEDIATE`.
- Сделайте так, чтобы тот же запрос во второй раз ничего не портил.
- Правила живут в коде, а самые важные ещё и в таблице (`PRIMARY KEY`, `CHECK`, `NOT NULL`).
- Никогда не редактируйте миграцию, которая уже где-то выполнена.
- Подробности ошибки — в журнал, клиенту — простое предложение.
- Если клиент не имеет права выбирать поле, например `id`, то этому полю не место в типе для входных данных.

## 5. Ваша очередь

Семь задач в [`code/src/lib.rs`](code/src/lib.rs): небольшой сервис заметок, от кодов состояния до списка, который
сохраняется весь или никак. Тесты вызывают маршруты без сети.

Три вещи, которые есть в готовом коде:

- `thiserror` — крейт, который пишет за вас `Display` и `From` для типа ошибки. Его `#[from]` заменяет тот `impl From`,
  который вы только что написали руками.
- `Path(id)` берёт число из пути, например `/notes/5`.
- `INSERT ... RETURNING id, text` возвращает созданную строку, поэтому с ним тоже работает `query_as`.

```bash
cargo test -p backend -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- Следующий блок курса сделает из этого сервис для других людей: настройки, журнал, проверка работоспособности,
  аккуратная остановка.
- По желанию: «Ошибки: глубже», когда ошибка должна сохранить для журнала свою причину.
