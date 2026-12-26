# Перший вебсервіс

> **Спочатку потрібно:** [Обробка помилок](../errors/uk.md).

Минулого разу програма навчилася пояснювати, що пішло не так. Тепер показники мають надсилати й інші пристрої: та сама
програма запускає **сервер**, який чекає на запити з мережі й відповідає на них.

**Коротко:** запит має метод (`GET` питає, `POST` надсилає) і шлях (`/report`). Сервер викликає функцію, яку ви для них
обрали, і повертає **код стану** (число, яке каже, як усе пройшло) та тіло відповіді.

**Нове тут:** маршрути, JSON, спільний для запитів стан, коди стану.

**Три рецепти.** Деякі рядки тут ви вживаєте раніше, ніж зможете їх повністю пояснити: `async` з `.await`,
`Arc<Mutex<...>>` і `#[derive(Serialize, Deserialize)]`. Зараз кожен отримує одне речення; перші два розбирає блок
«Конкурентність і async».

## 1. Запустіть

У теці курсу запустіть сервер на копії даних:

```bash
mkdir -p target
cp blocks/web-first/code/data/readings.txt target/web.txt
cargo run -p web-first -- target/web.txt serve
```

```text
listening on http://127.0.0.1:3000
```

`127.0.0.1` — це ваш власний комп'ютер: ніхто інший до цього сервера не дістанеться. Лишіть його працювати й відкрийте
**другий** термінал. `curl` є програмою, яка надсилає запити; з `-w ' (%{http_code})\n'` вона друкує після відповіді
код стану.

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

```text
{"periods":[{"from":"2026-01-31","to":"2026-02-28","result":"used 140"},{"from":"2026-02-28","to":"2026-03-31","result":"used 150"},{"from":"2026-03-31","to":"2026-04-15","result":"new meter"},{"from":"2026-04-15","to":"2026-04-30","result":"used 60"}],"highest":{"day":"2026-03-31","units":150}} (200)
```

Такий текстовий формат називається **JSON**: у `{...}` лежать поля з назвами, у `[...]` список. 200 означає «ось те, що
ви просили».

> Команди написано для термінала Linux чи macOS. У Windows беріть Git Bash: PowerShell по-своєму поводиться з
> лапками.

## 2. Передбачте

Надішліть один показник. Який код повернеться і що зміниться в `target/web.txt`? Запишіть, а тоді запустіть. Потім
запустіть ту саму команду **ще раз**, знову спершу передбачивши.

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":180}'
```

`-H` додає **заголовок**, рядок з описом запиту: тут «тіло є JSON». `-d` задає тіло; з ним `curl` бере метод `POST`.
Коли закінчите, зупиніть сервер клавішами Ctrl+C.

## 3. Зберіть

Далі у своєму пакеті `meterbook`. Повна програма кожного кроку лежить у [`code/examples`](code/examples), а
останнього: [`code/src/main.rs`](code/src/main.rs). Як і раніше, те, що вже є з такою самою назвою, **замініть**, а
нове додайте.
Ще раз скопіюйте до себе [`code/data/readings.txt`](code/data/readings.txt), щоб ваші відповіді збігалися з текстом.

Вебсервера в стандартній бібліотеці немає, тому програма бере **крейти** (чужі бібліотеки). `cargo add` записує
кожен у `Cargo.toml` разом з потрібними частинами (`features`). Уперше для цього потрібна мережа.

```bash
cargo add axum@0.8.9 --no-default-features --features http1,json,tokio
cargo add tokio@1.54.2 --no-default-features --features macros,net,rt-multi-thread,sync
```

`axum` — це вебсервер, `tokio` виконує водночас багато завдань, що чекають.

### Крок 1: сервер, який відповідає

Додайте вгорі файлу:

```rust
use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
```

Сервер теж може не запуститися (порт зайнятий), тому `AppError`, `describe` і `exit_code` отримують ще один варіант,
`Listen`, а рядок про використання згадує нову команду:

```rust
/// Everything that can stop the program.
#[derive(Debug)]
enum AppError {
    Usage,
    Read(io::Error),
    Line(usize, LineError),
    Input(LineError),
    WentDown(u32),
    Write(io::Error),
    Listen(io::Error),
}

fn describe(error: &AppError) -> String {
    match error {
        AppError::Usage => "usage: <file> [add <day> <value> [new] | serve]".to_string(),
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
        AppError::Input(error) => reason(error),
        AppError::WentDown(last) => format!("not added: the last value is already {last}"),
        AppError::Write(cause) => format!("cannot write the file: {cause}"),
        AppError::Listen(cause) => format!("cannot serve: {cause}"),
    }
}

/// 2: what the program was given is wrong. 1: the system failed.
fn exit_code(error: &AppError) -> u8 {
    match error {
        AppError::Usage | AppError::Line(..) | AppError::Input(_) | AppError::WentDown(_) => 2,
        AppError::Read(_) | AppError::Write(_) | AppError::Listen(_) => 1,
    }
}
```

Тепер сам сервер:

```rust
fn app() -> Router {
    Router::new().route("/", get(|| async { "meterbook is running\n" }))
}

async fn serve() -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(AppError::Listen)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app()).await.map_err(AppError::Listen)
}
```

- **Маршрут** поєднує шлях з обробником (handler): тут `GET /` отримує обробник, який відповідає сталим текстом.
  `|| async { ... }` — це замикання без параметрів.
- `TcpListener::bind` займає **порт** 3000: число, яке каже, якій програмі на комп'ютері призначене з'єднання.
- **Рецепт: `async` і `.await`.** Сервер здебільшого чекає. `async fn` — це функція, яка вміє призупинитися, поки чекає,
  а `.await` — це місце, де вона може стати на паузу і де ви отримуєте її результат.

`run` тепер розуміє слово `serve` і стає `async`, бо чекає на сервер:

```rust
async fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add" && args[1] != "serve") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 && args[1] == "serve" {
        return serve().await;
    }
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..])?;
    }
    report(&readings);
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            ExitCode::from(exit_code(&error))
        }
    }
}
```

`#[tokio::main]` — це друга половина рецепта: він дозволяє `main` бути `async` і запускає механізм, який її виконує.

```bash
cargo run -- readings.txt serve
```

У другому терміналі:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/
```

```text
meterbook is running
 (200)
```

Перед кожним новим кроком зупиняйте сервер клавішами Ctrl+C.

### Крок 2: звіт у JSON

Командний рядок і сервер мають показувати той самий звіт, тому спершу зберіть звіт як **значення**, а вже потім
друкуйте чи надсилайте. Третій крейт, `serde`, перетворює значення на JSON і назад:

```bash
cargo add serde@1.0.230 --features derive
```

Приведіть верхні рядки до такого вигляду:

```rust
use std::env;
use std::fs;
use std::io;
use std::process::ExitCode;
use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use tokio::net::TcpListener;
use tokio::sync::Mutex;
```

`use axum::{Json, Router};` бере дві назви з одного місця. Далі:

```rust
/// The use between two neighbouring readings, as the report says it.
#[derive(Serialize)]
struct Period {
    from: String,
    to: String,
    result: String,
}

#[derive(Serialize)]
struct Highest {
    day: String,
    units: u32,
}

/// The whole report: printed by the command line, sent as JSON by the server.
#[derive(Serialize)]
struct Report {
    periods: Vec<Period>,
    highest: Option<Highest>,
}

fn make_report(readings: &[Reading]) -> Report {
    let mut periods = Vec::new();
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        let result = match use_between(previous, next) {
            Use::Units(units) => format!("used {units}"),
            Use::NewMeter => "new meter".to_string(),
            Use::WentDown => "the reading went down".to_string(),
        };
        periods.push(Period {
            from: previous.day.clone(),
            to: next.day.clone(),
            result,
        });
    }
    let highest = highest(readings).map(|(day, units)| Highest {
        day: day.to_string(),
        units,
    });
    Report { periods, highest }
}

fn report(readings: &[Reading]) {
    let report = make_report(readings);
    for period in &report.periods {
        println!("{} .. {}: {}", period.from, period.to, period.result);
    }
    match report.highest {
        Some(highest) => println!("highest: {} units, up to {}", highest.units, highest.day),
        None => println!("nothing to compare yet"),
    }
}
```

- **Рецепт: `#[derive(Serialize)]`** пише код, що перетворює структуру на JSON. Назви полів стають назвами в JSON, у тому
  самому порядку.
- `map` в `Option` змінює значення всередині `Some`, а `None` лишає як є.
- `for period in &report.periods` позичає кожен елемент, тож звіт лишається цілим.

Кожен запит обробляється окремо, але всім потрібні ті самі показники:

```rust
type Shared = Arc<Mutex<Vec<Reading>>>;

async fn get_report(State(shared): State<Shared>) -> Json<Report> {
    let readings = shared.lock().await;
    Json(make_report(&readings))
}

fn app(readings: Vec<Reading>) -> Router {
    Router::new()
        .route("/report", get(get_report))
        .with_state(Arc::new(Mutex::new(readings)))
}

async fn serve(readings: Vec<Reading>) -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(AppError::Listen)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(readings))
        .await
        .map_err(AppError::Listen)
}
```

- `type` дає довгому типу коротку назву.
- **Рецепт: `Arc<Mutex<...>>`.** `Arc` дозволяє багатьом завданням разом володіти одним значенням. `Mutex` пускає до
  нього лише одне за раз: `lock().await` чекає своєї черги, а черга закінчується, коли `readings` виходить з області
  видимості.
- `with_state` віддає спільне значення обробникам. У `State(shared): State<Shared>` частина перед `:` — це шаблон, який
  дістає значення зі `State`.
- `Json<Report>` як тип результату надсилає звіт у JSON.

У `run` передайте показники серверу: замініть `return serve().await;` на `return serve(readings).await;`.

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

Ви отримаєте JSON з розділу «Запустіть» (200). `cargo run -- readings.txt` без `serve`, як і раніше, друкує текстовий
звіт.

### Крок 3: надходить показник

Змініть два рядки `use` і додайте один:

```rust
use axum::http::StatusCode;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
```

Тепер серверу потрібен і шлях, щоб зберігати файл. А ще тип для того, що надходить:

```rust
/// The readings and the file they are saved in.
struct Book {
    path: String,
    readings: Vec<Reading>,
}

type Shared = Arc<Mutex<Book>>;

/// The body of `POST /readings`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewReading {
    day: String,
    value: u32,
    #[serde(default)]
    new: bool,
}

/// Check input from the network with the same rules as a line of the file.
fn to_reading(input: &NewReading) -> Result<Reading, AppError> {
    let new = if input.new { " new" } else { "" };
    let line = format!("{} {}{new}", input.day, input.value);
    parse_line(&line).map_err(AppError::Input)
}
```

- `#[derive(Deserialize)]` — це той самий рецепт у зворотний бік: з JSON у структуру.
- `deny_unknown_fields` відхиляє поле з помилкою в назві, а не викидає його мовчки. `default` дозволяє клієнтові не
  писати `new`: тоді `bool` дорівнює `false`.
- **Даним з мережі не довіряють.** `day` з пробілом чи новим рядком усередині зіпсував би файл. Тому `to_reading` складає
  рядок і перевіряє його тим самим `parse_line`, яким читає файл.

```rust
async fn get_report(State(shared): State<Shared>) -> Json<Report> {
    let book = shared.lock().await;
    Json(make_report(&book.readings))
}

async fn add_reading(
    State(shared): State<Shared>,
    Json(input): Json<NewReading>,
) -> Result<(StatusCode, Json<Report>), (StatusCode, String)> {
    let reading =
        to_reading(&input).map_err(|error| (StatusCode::BAD_REQUEST, describe(&error)))?;
    let mut book = shared.lock().await;
    add(&mut book.readings, reading)
        .map_err(|error| (StatusCode::BAD_REQUEST, describe(&error)))?;
    if let Err(error) = save(&book.path, &book.readings) {
        book.readings.pop();
        return Err((StatusCode::BAD_REQUEST, describe(&error)));
    }
    Ok((StatusCode::CREATED, Json(make_report(&book.readings))))
}

fn app(book: Book) -> Router {
    Router::new()
        .route("/report", get(get_report))
        .route("/readings", post(add_reading))
        .with_state(Arc::new(Mutex::new(book)))
}

async fn serve(book: Book) -> Result<(), AppError> {
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .map_err(AppError::Listen)?;
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(book))
        .await
        .map_err(AppError::Listen)
}
```

Обробник повертає `Result`: ліворуч код і звіт, праворуч код і повідомлення, обидва як кортежі. `Json(input)` читає тіло
в `NewReading`; цей параметр має бути **останнім**. Коли файл не вдається записати, `pop()` знімає показник зі списку,
щоб пам'ять і файл не розходилися.

Наостанок `run` створює `Book`:

```rust
async fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add" && args[1] != "serve") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 && args[1] == "serve" {
        let book = Book {
            path: path.clone(),
            readings,
        };
        return serve(book).await;
    }
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..])?;
    }
    report(&readings);
    Ok(())
}
```

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
```

```text
not added: the last value is already 65 (400)
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":180}'
```

У відповідь прийде новий звіт з кодом `(201)`, «створено», а рядок з'явиться в `readings.txt`.

### Крок 4: код стану каже, кому тепер діяти

Зараз кожна невдача має код 400. Програма-клієнт вирішує, що робити далі, саме за кодом: 4xx означає «змініть свій
запит», 5xx означає «підвів сервер, а запит, можливо, правильний».

```rust
/// The status code for an error, and what to tell the client.
fn reply(error: &AppError) -> (StatusCode, String) {
    match error {
        AppError::Input(_) => (StatusCode::UNPROCESSABLE_ENTITY, describe(error)),
        AppError::WentDown(_) => (StatusCode::CONFLICT, describe(error)),
        _ => {
            eprintln!("error: {}", describe(error));
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the server failed, see its log".to_string(),
            )
        }
    }
}

async fn add_reading(
    State(shared): State<Shared>,
    Json(input): Json<NewReading>,
) -> Result<(StatusCode, Json<Report>), (StatusCode, String)> {
    let reading = to_reading(&input).map_err(|error| reply(&error))?;
    let mut book = shared.lock().await;
    add(&mut book.readings, reading).map_err(|error| reply(&error))?;
    if let Err(error) = save(&book.path, &book.readings) {
        book.readings.pop();
        return Err(reply(&error));
    }
    Ok((StatusCode::CREATED, Json(make_report(&book.readings))))
}
```

409 («конфлікт»): запит суперечить даним, які вже є. 422: JSON прочитано, але те, що в ньому написано, не має сенсу. Про
збій на своєму боці сервер клієнтові подробиць не каже: вони йдуть у власний вивід сервера.

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-06-30","value":100}'
```

```text
not added: the last value is already 180 (409)
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026 06 30","value":200}'
```

```text
expected a day, a value and maybe the word new (422)
```

Деяких відповідей ви не писали: `axum` дає їх сам ще до вашого обробника. 400 за зламаний JSON, 415 без заголовка
`content-type`, 422 за JSON не тієї форми, 404 за невідомий шлях.

> Клієнт, який не дочекався відповіді, може надіслати той самий показник ще раз, і програма додасть його двічі
> (`used 0`). Це виправляє пізніший блок, з базою даних.

## 4. Зламайте

На хвилину поміняйте місцями два параметри `add_reading`, щоб `Json(input)` стояв першим, і зберіть:

```bash
cargo build
```

Повідомлення довге. Його перший рядок:

```text
error[E0277]: the trait bound `fn(Json<NewReading>, State<_>) -> _ {add_reading}: Handler<_, _>` is not satisfied
```

Він означає: «ця функція не годиться в обробники». Чому? Параметр, який читає **тіло**, забирає його повністю, тому
робити це може лише останній. Тут компілятор цього не каже, тож згадайте про це, коли `post(...)` відмовиться від вашої
функції. Поверніть параметри на місця.
Компілятор також радить `#[axum::debug_handler]`: він пояснює більше, але є лише з можливістю `macros` в `axum`
(`cargo add axum@0.8.9 --features macros`).

> У кав'ярні подивитися на табло замовлень (GET /report) нічого не змінює, а зробити замовлення (POST /readings)
> означає передати заповнений бланк (JSON) і почути зрозумілу відповідь: «прийнято» (201), «бланк прочитано, але
> написане в ньому не має сенсу» (422) чи «зламалася кавомашина» (500). До спільної дошки замовлень бариста підходять
> по одному (Mutex), щоб не стерти чужий запис. Де порівняння не працює: біля стійки можна перепитати вголос, а клієнт
> у мережі не веде розмову — він вирішує, що робити далі, за самим кодом стану.

## 5. Ваша черга

Два інструменти для них: `text.trim()` прибирає пробіли з обох боків, а `for item in list.iter_mut()` дає змінювати
елементи списку під час обходу.

П'ять задач на іншу тему, таблицю очок вікторини (в останній за рівних очок перемагає команда, що стоїть у таблиці першою), у [`code/src/lib.rs`](code/src/lib.rs). Їхні тести надсилають запити
маршрутам без мережі:

```bash
cargo test -p web-first -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Далі вглиб

- У стандартному курсі наступний блок «Трейти й типи»: програма вчиться рахувати, скільки коштують одиниці.
- Шлях «Швидкий старт» закінчується тут: у вас є маленький вебсервіс.
