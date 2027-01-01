# Бекенд

> **Спочатку потрібно:** [Перший вебсервіс](../web-first/uk.md), [Ідіоми та безпека типів](../idioms/uk.md).

Ваш перший сервер тримав показники в пам'яті й щоразу переписував увесь файл. Для одного користувача за одним столом цього
досить. Тепер кілька клієнтів пишуть водночас, мережа губить відповіді, а світло може зникнути посеред запису. Саме для
цього існують **бази даних**.

**Коротко:** база зберігає дані й дбає про «все або нічого»; ваш код тримає правила; один тип помилки вирішує, що побачить
клієнт.

**Нове тут:** таблиця й SQL, значення, передані через `?`, міграції, транзакції, запит, який можна безпечно надіслати двічі,
`From` для помилок.

## 1. Запустіть

SQLite — це база даних в одному файлі. Вона працює всередині вашої програми, тож встановлювати нічого не треба. Перше
збирання триватиме довше.

```bash
mkdir -p target
cargo run -p backend -- target/readings.db import blocks/backend/code/data/readings.txt
cargo run -p backend -- target/readings.db import blocks/backend/code/data/readings.txt
```

```text
9 new, 0 already there
0 new, 9 already there
```

Другий запуск нічого не зіпсував. Тепер сервер:

```bash
cargo run -p backend -- target/readings.db serve
```

У другому терміналі:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

Ви отримаєте знайомий звіт і `(200)`. Зупиніть сервер клавішами Ctrl+C, запустіть знову й спитайте ще раз: показники на
місці.

## 2. Передбачте

Три запити до запущеного сервера. Який код стану отримає кожен?

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":61}'
```

<details>
<summary>Відповіді</summary>

```text
{"day":"2026-05-31","value":60,"new":false} (201)
{"day":"2026-05-31","value":60,"new":false} (200)
not added: there is already a reading of 2026-05-31 (409)
```

201: збережено. 200: таке вже є, усе гаразд. 409: про цей день сервер знає щось інше.

</details>

Друга відповідь важливіша, ніж здається. Телефон надсилає показник, сервер його зберігає, а відповідь губиться дорогою.
Телефон про це не знає й надсилає знову. Якщо повтор нічого не псує, клієнт може просто пробувати, доки не прийде відповідь.
Такий запит називають **ідемпотентним**.

## 3. Зберіть

Далі у своєму `meterbook`. Командний рядок лишається, як був, а поруч з'являється друга програма, `server`, яка користується
тією самою бібліотекою. У теці курсу бібліотека називається `backend::meterbook`, у вас — `meterbook`.

```bash
cargo add axum@0.8.9 --no-default-features --features http1,json,tokio
cargo add serde@1.0.230 --features derive
cargo add tokio@1.54.2 --no-default-features --features macros,net,rt-multi-thread
cargo add sqlx@0.9.1 --no-default-features --features macros,migrate,runtime-tokio,sqlite
```

У `Cargo.toml`, під `[package]`, додайте `default-run = "meterbook"`, якщо його там ще немає. Тоді просте `cargo run` і далі означатиме командний
рядок.

### Крок 1: бібліотека відчиняє двері

Серверу потрібні показники й правило, що за чим може йти. У `lib.rs` зробіть публічними (`pub`) `Kind`, `Reading` з усіма
трьома полями, `report` і `load`. Обидва типи отримують ще й `#[derive(Debug, Clone, PartialEq)]` (а `Kind` також `Copy`).

Досі правило сиділо всередині `add`, разом із `Vec`. У базі ніякого `Vec` немає, тож винесіть правило назовні:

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

`cargo test` і далі проходить: для командного рядка нічого не змінилося.

### Крок 2: таблиця

База зберігає **таблиці** зі сталими стовпцями. Таблицю описують мовою баз даних, **SQL**, у файлі
`migrations/0001_readings.sql` поруч із `src`:

```sql
CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0),
    new_meter BOOLEAN NOT NULL
);
```

`PRIMARY KEY` обіцяє, що на кожен день є лише один рядок. `CHECK` не пускає від'ємного значення. Ці обіцянки база виконує,
навіть якщо у вашому коді помилка.

Цей файл — **міграція**: пронумерований крок, який оновлює таблиці. Програма носить ці файли в собі, а база пам'ятає, які з
них уже виконано. Щоб Cargo помічав нові, покладіть поруч із `Cargo.toml` такий `build.rs`:

```rust
//! `sqlx::migrate!` embeds the migration files at compile time: rebuild when they change.

fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

Тепер `src/bin/server/store.rs`, єдиний файл, який знає SQL. Спершу його помилки:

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

`impl From<sqlx::Error> for StoreError` дечого навчає `?`: коли функція повертає `StoreError`, а база зламалася, `?`
перетворює помилку сам. Тож `map_err` біля кожного запиту більше не потрібен.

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

- `FromRow` заповнює структуру зі стовпців із такими самими назвами.
- База теж іззовні: у файл могла писати інша програма. Тому текст стає `Day` лише через `parse`.
- `SqlitePool` тримає відкритими кілька з'єднань і позичає їх. Клонувати його дешево: усі клони користуються тими самими
  з'єднаннями.

### Крок 3: все або нічого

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

- **`?` у тексті SQL — це місце для значення**, а заповнює його `bind`. Значення подорожує окремо від тексту. Ніколи не
  вклеюйте його через `format!`: значення на зразок `x' OR '1'='1` стало б частиною команди. Це **SQL-ін'єкція**.
- **Транзакція** робить із кількох кроків один. Лишає їх тільки `commit`. Якщо функція вийде раніше, через `?` чи тому, що
  зникло світло, усе від `begin` буде скасовано.
- `BEGIN IMMEDIATE` одразу каже: «я писатиму». Тоді жоден інший запит не встигне нічого записати між нашим поглядом на
  останній показник і нашим `INSERT`. Що буває без цього, побачите нижче.
- `fetch_all`, `fetch_optional` і `fetch_one` кажуть, скільки рядків ви очікуєте.
- `transpose` робить з `Option<Result<..>>` тип `Result<Option<..>>`, щоб можна було поставити `?`.

`src/bin/server/main.rs` починається з однієї команди:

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

(Число, звісно, залежить від вашого файлу.) Компілятор попереджає, що `all` і `put` ще ніхто не викликає. Це зробить
наступний крок.

### Крок 4: маршрути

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

Один тип на всі способи, якими запит може не вдатися, і одне місце, де він стає відповіддю:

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

`IntoResponse` — трейт, якого axum вимагає від усього, що повертає обробник. Тепер його має `ApiError`, тож обробники можуть
повертати `Result` і користуватися `?`. **Що саме зламалося в базі, іде в журнал.** Клієнт отримує просте речення, бо такі
тексти розповідають чужим людям, як називаються ваші таблиці.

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

Порівняйте зі своїм першим сервером: `Arc<Mutex<...>>` більше немає. Спільне в запитів тепер — база, і вона дає їм писати по
черзі.

```rust
async fn serve(database: &str) -> Result<(), Stop> {
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    let failed = |error| (format!("cannot serve: {error}"), 1);
    let listener = TcpListener::bind("127.0.0.1:3000").await.map_err(failed)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(pool)).await.map_err(failed)
}
```

У `run` додайте гілку:

```rust
        [database, "serve"] => serve(database).await,
```

а рядок із підказкою хай каже `import <file> | serve`. Початок файлу тепер такий:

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

[Хто відповідає на запит і з яким кодом](pictures.yaml#request)

> Нотаріус вносить продаж будинку до реєстру, лише коли підписали всі; якщо хтось пішов, аркуш рвуть, і нічого не сталося.
> Це транзакція. А якщо ви прийдете з тим самим папером удруге, нотаріус скаже: «це вже є в реєстрі». Де порівняння не
> працює: нотаріус помітить, якщо щось дивне. База перевіряє лише те, що ви записали в таблиці та у своєму коді.

## 4. Зламайте

**Заберіть `IMMEDIATE`.** У `put` напишіть `pool.begin()` замість `pool.begin_with("BEGIN IMMEDIATE")`. Поки запити йдуть по
одному, усе ніби працює. Тест `many_clients_at_once_do_not_break_the_rules` у [`code/src/main.rs`](code/src/main.rs) надсилає
28 запитів водночас, і тоді на деякі сервер відповідає 500:

```text
error: the database failed: error returned from database: (code: 5) database is locked
```

Дві транзакції вже прочитали дані, і тепер обидві хочуть писати. Кожна мусила б чекати, доки закінчить інша, тож одній із
них SQLite відмовляє. Пробуючи руками, такої помилки не знайти.

**Змініть міграцію, яку вже виконано.** У `0001_readings.sql` перейменуйте `value` на `units` і запустіть програму:

```text
error: the database failed: migration 1 was previously applied but has been modified
```

І добре: інакше ваша база й нова відрізнялися б, і ніхто б про це не знав. Поверніть як було. Зміна таблиць — це завжди
**новий** файл, `0002_...sql`.

**Складіть SQL через `format!`.** sqlx приймає лише текст, який стоїть у вашому коді:

```text
error[E0277]: dynamic SQL strings should be audited for possible injections
```

## Короткі правила

- Значення потрапляють в SQL через `bind`, завжди.
- Кроки, які мають відбутися разом, кладіть в одну транзакцію. Якщо спершу читаєте, а потім пишете: `BEGIN IMMEDIATE`.
- Зробіть так, щоб той самий запит удруге нічого не псував.
- Правила живуть у коді, а найважливіші ще й у таблиці (`PRIMARY KEY`, `CHECK`, `NOT NULL`).
- Ніколи не редагуйте міграцію, яку вже десь виконано.
- Подробиці помилки в журнал, клієнтові просте речення.
- Якщо клієнт не має права обирати поле, як-от `id`, то цьому полю не місце в типі для вхідних даних.

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): невеликий сервіс нотаток, від кодів стану до списку, який зберігається весь
або ніяк. Тести викликають маршрути без мережі.

Три речі, які є в готовому коді:

- `thiserror` — крейт, який пише за вас `Display` і `From` для типу помилки. Його `#[from]` заміняє той `impl From`, який ви
  щойно написали руками.
- `Path(id)` бере число зі шляху, як-от `/notes/5`.
- `INSERT ... RETURNING id, text` повертає створений рядок, тож із ним теж працює `query_as`.

```bash
cargo test -p backend -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- Наступний блок курсу зробить із цього сервіс для інших людей: налаштування, журнал, перевірка працездатності, акуратна зупинка.
- За бажанням: «Помилки: глибше», коли помилка має зберегти для журналу свою причину.
