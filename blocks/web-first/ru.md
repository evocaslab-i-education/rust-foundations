# Первый веб-сервис

> **Сначала нужно:** Обработка ошибок.

В прошлый раз программа научилась объяснять, что пошло не так. Теперь показания должны присылать и другие устройства: та
же программа запускает **сервер**, который ждёт запросов из сети и отвечает на них.

**Коротко:** у запроса есть метод (`GET` спрашивает, `POST` отправляет) и путь (`/report`). Сервер вызывает функцию,
которую вы для них выбрали, и возвращает **код состояния** (число, которое говорит, как всё прошло) и тело ответа.

**Новое здесь:** маршруты, JSON, общее для запросов состояние, коды состояния.

**Три рецепта.** Некоторые строки здесь вы используете раньше, чем сможете полностью их объяснить: `async` с `.await`,
`Arc<Mutex<...>>` и `#[derive(Serialize, Deserialize)]`. Сейчас каждый получает одно предложение; первые два разбирает
блок «Конкурентность и async».

## 1. Запустите

В папке курса запустите сервер на копии данных:

```bash
mkdir -p target
cp blocks/web-first/code/data/readings.txt target/web.txt
cargo run -p web-first -- target/web.txt serve
```

```text
listening on http://127.0.0.1:3000
```

`127.0.0.1` — это ваш собственный компьютер: никто другой до этого сервера не доберётся. Оставьте его работать и
откройте **второй** терминал. `curl` — программа, которая отправляет запросы; с `-w ' (%{http_code})\n'` она печатает
после ответа код состояния.

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

```text
{"periods":[{"from":"2026-01-31","to":"2026-02-28","result":"used 140"},{"from":"2026-02-28","to":"2026-03-31","result":"used 150"},{"from":"2026-03-31","to":"2026-04-15","result":"new meter"},{"from":"2026-04-15","to":"2026-04-30","result":"used 60"}],"highest":{"day":"2026-03-31","units":150}} (200)
```

Такой текстовый формат называется **JSON**: в `{...}` лежат поля с именами, в `[...]` — список. 200 означает «вот то,
что вы просили».

> Команды написаны для терминала Linux или macOS. В Windows используйте Git Bash: PowerShell по-своему обращается с
> кавычками.

## 2. Предскажите

Отправьте одно показание. Какой код вернётся и что изменится в `target/web.txt`? Запишите, а потом запустите. Затем
запустите ту же команду **ещё раз**, снова сначала предсказав.

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'content-type: application/json' -d '{"day":"2026-05-31","value":180}'
```

`-H` добавляет **заголовок**, строку с описанием запроса: здесь «тело — это JSON». `-d` задаёт тело; с ним `curl` берёт
метод `POST`. Когда закончите, остановите сервер клавишами Ctrl+C.

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Полная программа каждого шага лежит в [`code/examples`](code/examples), а
последнего — в [`code/src/main.rs`](code/src/main.rs). Как и раньше, то, что уже есть с таким же именем, **замените**, а
новое добавьте. Ещё раз скопируйте к себе [`code/data/readings.txt`](code/data/readings.txt), чтобы ваши ответы
совпадали с текстом.

Веб-сервера в стандартной библиотеке нет, поэтому программа берёт **крейты** (чужие библиотеки). `cargo add` записывает
каждый в `Cargo.toml` вместе с нужными частями (`features`). В первый раз для этого нужна сеть.

```bash
cargo add axum@0.8.9 --no-default-features --features http1,json,tokio
cargo add tokio@1.54.2 --no-default-features --features macros,net,rt-multi-thread,sync
```

`axum` — это веб-сервер, `tokio` выполняет одновременно много ожидающих задач.

### Шаг 1: сервер, который отвечает

Добавьте в начало файла:

```rust
use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;
```

Сервер тоже может не запуститься (порт занят), поэтому `AppError`, `describe` и `exit_code` получают ещё один вариант,
`Listen`, а строка об использовании упоминает новую команду:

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

Теперь сам сервер:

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

- **Маршрут** соединяет путь с обработчиком (handler): здесь `GET /` получает обработчик, который отвечает постоянным
  текстом. `|| async { ... }` — это замыкание без параметров.
- `TcpListener::bind` занимает **порт** 3000: число, которое говорит, какой программе на компьютере предназначено
  соединение.
- **Рецепт: `async` и `.await`.** Сервер в основном ждёт. `async fn` — это функция, которая умеет приостановиться, пока
  ждёт, а `.await` — место, где она может встать на паузу и где вы получаете её результат.

`run` теперь понимает слово `serve` и становится `async`, потому что ждёт сервер:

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

`#[tokio::main]` — вторая половина рецепта: он позволяет `main` быть `async` и запускает механизм, который её выполняет.

```bash
cargo run -- readings.txt serve
```

Во втором терминале:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/
```

```text
meterbook is running
 (200)
```

Перед каждым новым шагом останавливайте сервер клавишами Ctrl+C.

### Шаг 2: отчёт в JSON

Командная строка и сервер должны показывать один и тот же отчёт, поэтому сначала соберите отчёт как **значение**, а уже
потом печатайте или отправляйте. Третий крейт, `serde`, превращает значения в JSON и обратно:

```bash
cargo add serde@1.0.230 --features derive
```

Приведите верхние строки к такому виду:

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

`use axum::{Json, Router};` берёт два имени из одного места. Дальше:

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

- **Рецепт: `#[derive(Serialize)]`** пишет код, который превращает структуру в JSON. Имена полей становятся именами в
  JSON, в том же порядке.
- `map` у `Option` меняет значение внутри `Some`, а `None` оставляет как есть.
- `for period in &report.periods` заимствует каждый элемент, поэтому отчёт остаётся целым.

Каждый запрос обрабатывается отдельно, но всем нужны одни и те же показания:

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

- `type` даёт длинному типу короткое имя.
- **Рецепт: `Arc<Mutex<...>>`.** `Arc` позволяет многим задачам вместе владеть одним значением. `Mutex` подпускает к
  нему только одну за раз: `lock().await` ждёт своей очереди, а очередь заканчивается, когда `readings` выходит из
  области видимости.
- `with_state` отдаёт общее значение обработчикам. В `State(shared): State<Shared>` часть перед `:` — это шаблон,
  который достаёт значение из `State`.
- `Json<Report>` как тип результата отправляет отчёт в JSON.

В `run` передайте показания серверу: замените `return serve().await;` на `return serve(readings).await;`.

```bash
cargo run -- readings.txt serve
```

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
```

Вы получите JSON из раздела «Запустите» (200). `cargo run -- readings.txt` без `serve` по-прежнему печатает текстовый
отчёт.

### Шаг 3: приходит показание

Измените две строки `use` и добавьте одну:

```rust
use axum::http::StatusCode;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};
```

Теперь серверу нужен и путь, чтобы сохранять файл. А ещё — тип для того, что приходит:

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

- `#[derive(Deserialize)]` — тот же рецепт в обратную сторону: из JSON в структуру.
- `deny_unknown_fields` отклоняет поле с опечаткой в имени, а не выбрасывает его молча. `default` позволяет клиенту не
  писать `new`: тогда `bool` равен `false`.
- **Данным из сети не доверяют.** `day` с пробелом или переводом строки внутри испортил бы файл. Поэтому `to_reading`
  составляет строку и проверяет её той же `parse_line`, которая читает файл.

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

Обработчик возвращает `Result`: слева код и отчёт, справа код и сообщение, оба в виде кортежа. `Json(input)` читает тело
в `NewReading`; этот параметр должен быть **последним**. Когда файл не удаётся записать, `pop()` снимает показание со
списка, чтобы память и файл не расходились.

Напоследок `run` создаёт `Book`:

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

В ответ придёт новый отчёт с кодом `(201)`, «создано», а строка появится в `readings.txt`.

### Шаг 4: код состояния говорит, чей теперь ход

Сейчас у каждой неудачи код 400. Программа-клиент решает, что делать дальше, именно по коду: 4xx означает «измените свой
запрос», 5xx — «подвёл сервер, а запрос, возможно, правильный».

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

409 («конфликт»): запрос противоречит данным, которые уже есть. 422: JSON прочитан, но то, что в нём написано, не имеет
смысла. О сбое на своей стороне сервер не сообщает клиенту подробностей: они идут в собственный вывод сервера.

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

Некоторых ответов вы не писали: `axum` даёт их сам ещё до вашего обработчика. 400 за сломанный JSON, 415 без заголовка
`content-type`, 422 за JSON не той формы, 404 за неизвестный путь.

> Клиент, который не дождался ответа, может отправить то же показание ещё раз, и программа добавит его дважды
> (`used 0`). Это исправляет более поздний блок, с базой данных.

## 4. Сломайте

На минуту поменяйте местами два параметра `add_reading`, чтобы `Json(input)` стоял первым, и соберите:

```bash
cargo build
```

Сообщение длинное. Его первая строка:

```text
error[E0277]: the trait bound `fn(Json<NewReading>, State<_>) -> _ {add_reading}: Handler<_, _>` is not satisfied
```

Она означает: «эта функция не годится в обработчики». Почему? Параметр, который читает **тело**, забирает его целиком,
поэтому делать это может только последний. Компилятор здесь этого не говорит, так что вспомните об этом, когда
`post(...)` откажется от вашей функции. Он также советует `#[axum::debug_handler]`: тот объясняет больше, но есть только
с возможностью `macros` в `axum` (`cargo add axum@0.8.9 --features macros`). Верните параметры на места.

> В кофейне посмотреть на табло заказов (GET /report) ничего не меняет, а сделать заказ (POST /readings) — значит
> передать заполненный бланк (JSON) и услышать ясный ответ: «принято» (201), «в этом бланке нет смысла» (422) или
> «сломалась кофемашина» (500). К общей доске заказов бариста подходят по одному (Mutex), чтобы не стереть чужую запись.
> Где сравнение не работает: у стойки можно переспросить вслух, а сетевой клиент решает, что делать дальше, только по
> коду состояния.

## 5. Ваша очередь

Два инструмента для них: `text.trim()` убирает пробелы с обеих сторон, а `for item in list.iter_mut()` позволяет менять
элементы списка во время обхода.

Пять задач на другую тему, таблицу очков викторины (в последней при равных очках побеждает команда, которая стоит в
таблице первой), в [`code/src/lib.rs`](code/src/lib.rs). Их тесты отправляют запросы маршрутам без сети:

```bash
cargo test -p web-first -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- В стандартном курсе следующий блок — «Трейты и типы»: программа учится считать, сколько стоят единицы.
- Путь «Быстрый старт» заканчивается здесь: у вас есть маленький веб-сервис.
