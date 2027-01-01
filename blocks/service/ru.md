# Сервис для реальных пользователей

> **Сначала нужно:** Бэкенд, Конкурентность и async.

Ваш сервер работает, пока вы сидите рядом. *Сервис* работает, пока вы спите. Тогда в терминал никто не смотрит,
запускает программу кто-то другой, а однажды её придётся остановить посреди запроса.

**Коротко:** программа проверяет настройки на старте, пишет в журнал строку о каждом запросе, говорит, работоспособна ли
она, не принимает ничего бесконечного и останавливается, не теряя работы.

**Новое здесь:** переменные окружения как настройки, `tracing`, middleware, проверки работоспособности, счётчики,
ограничения, чистая остановка.

## 1. Запустите

```bash
mkdir -p target
export METERBOOK__DATABASE=target/service.db
cargo run -p service -- import blocks/service/code/data/readings.txt
cargo run -p service -- serve
```

`export` задаёт переменную для всех программ, которые вы запустите из этого терминала. В PowerShell это
`$env:METERBOOK__DATABASE = "target/service.db"`. Во втором терминале:

```bash
curl http://127.0.0.1:3000/report
curl http://127.0.0.1:3000/readyz
curl http://127.0.0.1:3000/metrics
```

`/readyz` отвечает `ready`. Теперь посмотрите на первый терминал. Там строка о каждом запросе (здесь она сокращена):

```text
{"timestamp":"...","level":"INFO","fields":{"message":"request","method":"GET","path":"/report","status":200,"millis":0},...}
```

Остановите сервер клавишами Ctrl+C. Он скажет `stopping: finishing the open requests`, а потом `stopped`.

## 2. Предскажите

Два вопроса. Сначала запишите свои ответы.

1. Что будет, если в настройке чепуха? `METERBOOK__TIMEOUT_SECONDS=soon cargo run -p service -- serve`
2. Кто-то отправил половину показания, и тут вы нажимаете Ctrl+C. Пропадёт ли показание?

Второе можно проверить. Снова запустите сервер, наберите это во втором терминале и за три секунды успейте нажать Ctrl+C
в первом:

```bash
(printf '{"day":"2026-05-31",'; sleep 3; printf '"value":60}') | curl -X POST -H 'content-type: application/json' -T - http://127.0.0.1:3000/readings
```

<details>
<summary>Ответы</summary>

Первый сервер вообще не запустится и назовёт, что не так:

```text
error: METERBOOK__TIMEOUT_SECONDS is `soon`, expected a number from 1 to 60
```

Второй дождётся остатка, сохранит показание, ответит и только тогда завершится:

```text
{"day":"2026-05-31","value":60,"new":false}
```

Если обратиться к серверу в эти три секунды, ответа не будет: новых соединений он уже не принимает.

</details>

## 3. Соберите

Продолжайте в сервере своего `meterbook`.

```bash
cargo add tokio@1.54.2 --no-default-features --features io-util,macros,net,rt-multi-thread,signal,time
cargo add tokio-util@0.7.20 --no-default-features
cargo add tower-http@0.7.0 --no-default-features --features timeout
cargo add tracing@0.1.45
cargo add tracing-subscriber@0.3.24 --no-default-features --features env-filter,fmt,json,std
```

### Шаг 1: настройки, проверенные на старте

Какой адрес, какая база, сколько может длиться запрос — на каждой машине это разное, поэтому в коде такому не место.
Сервисы получают эти значения в *переменных окружения*. Новый файл, `src/bin/server/settings.rs`:

```rust
//! The settings: read once, at the start, and checked there.

use std::fmt;
use std::net::SocketAddr;
use std::str::FromStr;
use std::time::Duration;

/// Everything that can be set from outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub address: SocketAddr,
    pub database: String,
    /// How long one request may take.
    pub timeout: Duration,
}

/// A variable whose value cannot be used.
#[derive(Debug, PartialEq)]
pub struct BadSetting {
    pub name: &'static str,
    pub value: String,
    pub expected: &'static str,
}

impl fmt::Display for BadSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let BadSetting {
            name,
            value,
            expected,
        } = self;
        write!(f, "{name} is `{value}`, expected {expected}")
    }
}

impl Settings {
    /// `lookup` finds the value of a variable: the environment in the program, a closure in a test.
    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Settings, BadSetting> {
        let address = value(
            &lookup,
            "METERBOOK__ADDRESS",
            SocketAddr::from(([127, 0, 0, 1], 3000)),
            "an address such as 127.0.0.1:3000",
        )?;
        let seconds = value(
            &lookup,
            "METERBOOK__TIMEOUT_SECONDS",
            5,
            "a number from 1 to 60",
        )?;
        if !(1..=60).contains(&seconds) {
            return Err(BadSetting {
                name: "METERBOOK__TIMEOUT_SECONDS",
                value: seconds.to_string(),
                expected: "a number from 1 to 60",
            });
        }
        Ok(Settings {
            address,
            database: lookup("METERBOOK__DATABASE").unwrap_or_else(|| "readings.db".to_string()),
            timeout: Duration::from_secs(seconds),
        })
    }
}

/// The value of one variable, or `default` if it is not set. A bad value is never replaced silently.
fn value<T: FromStr>(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &'static str,
    default: T,
    expected: &'static str,
) -> Result<T, BadSetting> {
    let Some(value) = lookup(name) else {
        return Ok(default);
    };
    value.parse().map_err(|_| BadSetting {
        name,
        value,
        expected,
    })
}
```

- **«Нет» и «неверно» — разные случаи.** Для отсутствующей переменной есть безопасное значение по умолчанию. Неверное
  значение останавливает программу. Если бы оно молча заменялось значением по умолчанию, вы искали бы ошибку часами.
- **Всё читается один раз.** Ошибка вылезет на старте, пока вы смотрите, а не ночью.
- `read` не спрашивает окружение сама, а принимает функцию. Тест даёт ей замыкание. Окружение общее для всех тестов,
  поэтому изменение в одном мешало бы другим.
- Имена начинаются с имени программы. Простое `TIMEOUT` может уже что-то означать для другой.

В `main.rs` (с `mod settings;` и `use settings::Settings;`) функция `run` сначала читает настройки, поэтому база больше не аргумент:

```rust
async fn run(args: &[String]) -> Result<(), Stop> {
    let settings =
        Settings::read(|name| env::var(name).ok()).map_err(|error| (error.to_string(), 2))?;
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["import", file] => import(&settings, file).await.map_err(|error| stop(&error)),
        ["serve"] => serve(&settings).await,
        ["healthcheck"] if watch::is_ready(settings.address).await => Ok(()),
        ["healthcheck"] => Err(("the service is not ready".to_string(), 1)),
        _ => Err(("usage: import <file> | serve | healthcheck".to_string(), 2)),
    }
}
```

`import` и `serve` принимают `&settings`. В условии `if watch::is_ready(..)` тоже можно ждать через `.await`; саму
функцию вы напишете в шаге 3.

### Шаг 2: журнал, который прочитает программа

```rust
#[tokio::main]
async fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .init();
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

Для всего, что сервис рассказывает о себе, `tracing` заменяет `println!`. У каждой записи есть уровень (`error`, `warn`,
`info`, `debug`, `trace`) и *поля*, а `.json()` пишет по одному объекту JSON на строку. Поэтому можно спросить: «все
запросы с кодом 500 после девяти часов». Уровень задаёт переменная `RUST_LOG`; без неё действует `info`.

В `ApiError` вместо `eprintln!` теперь:

```rust
                tracing::error!(%error, "a request failed");
```

`%error` — это поле с именем `error`, записанное через `Display`; `?error` взяло бы `Debug`.

Теперь у запросов общий не только пул. В `main.rs`:

```rust
/// What all requests share. A clone is cheap and means the same things.
#[derive(Clone)]
struct App {
    pool: SqlitePool,
    /// Set when the service has to stop.
    stopping: CancellationToken,
    counts: Arc<Counts>,
}
```

В обработчиках `State(pool): State<SqlitePool>` становится `State(app): State<App>`, а `&pool` становится `&app.pool`.
(Если ваш сервер уже проверяет ключи, так же изменятся два его `impl FromRequestParts<SqlitePool>`: на
`impl FromRequestParts<App>`.)

Каждый обработчик мог бы сам писать свою строку в журнал, и когда-нибудь кто-то об этом забыл бы. *Middleware* работает
вокруг всех обработчиков. С него начинается файл `watch.rs` (добавьте `mod watch;` в `main.rs`):

```rust
//! What the service tells about itself: a log line for each request, its health and its numbers.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::App;

/// Numbers that only grow. Many requests may add to them at the same time.
#[derive(Default)]
pub struct Counts {
    requests: AtomicU64,
    failures: AtomicU64,
}

/// Runs around every request. The query and the body may hold secrets, so they are not logged.
pub async fn observe(State(app): State<App>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let start = Instant::now();
    let response = next.run(request).await;
    let status = response.status();
    app.counts.requests.fetch_add(1, Ordering::Relaxed);
    if status.is_server_error() {
        app.counts.failures.fetch_add(1, Ordering::Relaxed);
    }
    let millis = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
    tracing::info!(%method, path, status = status.as_u16(), millis, "request");
    response
}
```

`next.run(request).await` вызывает остальное, то есть обработчик. До этой строки вы видите запрос, после неё — ответ.
`fetch_add` — это атомарное «прочитать, прибавить, записать», поэтому ни один запрос не потеряется, даже когда их много
одновременно.

**В журнал идёт путь, но не строка запроса, не заголовки и не тело.** Там путешествуют пароли и ключи. Что однажды
попало в журнал, то трудно оттуда убрать.

### Шаг 3: «как вы себя чувствуете?»

Никто не смотрит на ваш сервис всё время, но машина может спрашивать его каждые несколько секунд. Вопросов у неё два, и
они разные:

```rust
/// Is the process alive? If not, it is restarted. So nothing else is asked here.
pub async fn live() -> &'static str {
    "alive\n"
}

/// May new requests come here? Not without the database, and not while we stop.
pub async fn ready(State(app): State<App>) -> (StatusCode, &'static str) {
    if app.stopping.is_cancelled() {
        return (StatusCode::SERVICE_UNAVAILABLE, "stopping\n");
    }
    match sqlx::query("SELECT 1").execute(&app.pool).await {
        Ok(_) => (StatusCode::OK, "ready\n"),
        Err(error) => {
            tracing::error!(%error, "the database does not answer");
            (StatusCode::SERVICE_UNAVAILABLE, "no database\n")
        }
    }
}

/// The numbers in the text format of Prometheus, a common program for this.
pub async fn metrics(State(app): State<App>) -> String {
    format!(
        "# TYPE http_requests_total counter\nhttp_requests_total {}\n\
         # TYPE http_failures_total counter\nhttp_failures_total {}\n",
        app.counts.requests.load(Ordering::Relaxed),
        app.counts.failures.load(Ordering::Relaxed),
    )
}
```

- **Жив?** (`/healthz`) Если нет, процесс *перезапускают*. Поэтому о базе здесь не спрашивают: если не работает она,
  перезапуск вашего сервиса не поможет, а только добавит хлопот.
- **Готов?** (`/readyz`) Если нет, сервис какое-то время *не получает новых запросов*, и никто его не перезапускает.
- **Метрики** (`/metrics`) — это числа во времени: сколько запросов, сколько сбоев. Prometheus — программа, которая
  собирает их и рисует кривые.

Машина без `curl` тоже может спросить, причём той же самой программой: `server healthcheck`.

```rust
/// Ask the service at `address` whether it is ready. This is a second run of the same program, so a
/// machine without `curl` can check it too.
pub async fn is_ready(mut address: SocketAddr) -> bool {
    // `0.0.0.0` and `::` mean "listen everywhere". One cannot call there, but one can call oneself.
    if address.ip().is_unspecified() {
        address.set_ip(match address.ip() {
            IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    let ask = async {
        let mut stream = TcpStream::connect(address).await?;
        stream
            .write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await?;
        // The answer begins with these 12 bytes. We do not need more.
        let mut start = [0; 12];
        stream.read_exact(&mut start).await?;
        Ok::<_, std::io::Error>(start)
    };
    let answer = tokio::time::timeout(Duration::from_secs(2), ask).await;
    matches!(answer, Ok(Ok(start)) if &start == b"HTTP/1.1 200")
}
```

### Шаг 4: ничего без ограничений

```rust
/// All routes, with the limits around them and the log around everything.
fn app(state: App, timeout: Duration) -> Router {
    let routes = Router::new()
        .route("/readings", get(get_readings).post(add_reading))
        .route("/report", get(get_report))
        .route("/healthz", get(watch::live))
        .route("/readyz", get(watch::ready))
        .route("/metrics", get(watch::metrics));
    limits(routes, timeout)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            watch::observe,
        ))
        .with_state(state)
}

/// No request may be larger than 4 KiB or take longer than `timeout`.
fn limits<S: Clone + Send + Sync + 'static>(routes: Router<S>, timeout: Duration) -> Router<S> {
    routes
        .layer(DefaultBodyLimit::max(4 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            timeout,
        ))
}
```

- Тело больше 4 КиБ получит 413. Иначе кто-нибудь мог бы заполнить вам память.
- Кто не дождался ответа за `timeout`, получит 503, а обработчик будет брошен на своём `.await`. Вреда от этого нет:
  транзакция без `commit` отменяется.
- **Последний `.layer` — внешний.** Журнал оборачивает ограничения, поэтому видит и то, что они отклонили.

### Шаг 5: остановиться, не теряя работы

Когда сервис останавливают или заменяют новой версией, процесс сначала получает сигнал `SIGTERM`: «пожалуйста,
завершайся». Если через какое-то время он ещё жив (10 секунд в Docker, 30 в Kubernetes), приходит `SIGKILL`, а от него
отказаться нельзя.

```rust
/// Wait for Ctrl+C or for `SIGTERM`, with which a machine asks a program to end.
async fn stop_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}

/// Answer requests until `state.stopping`; then finish the open ones and close the database.
async fn run_until(
    listener: TcpListener,
    state: App,
    timeout: Duration,
) -> Result<(), std::io::Error> {
    let stopping = state.stopping.clone();
    let pool = state.pool.clone();
    axum::serve(listener, app(state, timeout))
        .with_graceful_shutdown(async move { stopping.cancelled().await })
        .await?;
    pool.close().await;
    Ok(())
}

async fn serve(settings: &Settings) -> Result<(), Stop> {
    let failed = |error| (format!("cannot serve: {error}"), 1);
    let pool = store::open(&settings.database)
        .await
        .map_err(|error| stop(&error))?;
    let state = App {
        pool,
        stopping: CancellationToken::new(),
        counts: Arc::new(Counts::default()),
    };
    let listener = TcpListener::bind(settings.address).await.map_err(failed)?;
    tracing::info!(address = %settings.address, "listening");

    let stopping = state.stopping.clone();
    tokio::spawn(async move {
        if let Err(error) = stop_signal().await {
            tracing::error!(%error, "cannot wait for a stop signal");
        }
        tracing::info!("stopping: finishing the open requests");
        stopping.cancel();
    });
    run_until(listener, state, settings.timeout)
        .await
        .map_err(failed)?;
    tracing::info!("stopped");
    Ok(())
}
```

- `CancellationToken` вы знаете по собственным задачам. Здесь одна задача ждёт сигнала, а узнают о нём все, у кого есть
  клон токена: и axum, и `/readyz`.
- `with_graceful_shutdown` не принимает новых соединений и ждёт открытые запросы. Они закончатся, потому что в шаге 4
  получили предел.
- `#[cfg(unix)]` компилирует часть кода только для Linux и macOS; в Windows нет `SIGTERM`.

Начало `main.rs` теперь такое (если ваш сервер проверяет ключи, оставьте и их строки `mod` и `use`):

```rust
mod settings;
mod store;
mod watch;

use std::env;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use meterbook::day::Day;
use meterbook::{Kind, Reading, describe, exit_code, load, report};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;
use tower_http::timeout::TimeoutLayer;
use tracing_subscriber::EnvFilter;

use settings::Settings;
use store::{StoreError, Stored};
use watch::Counts;
```

[Как сервис останавливается после `SIGTERM`](pictures.yaml#shutdown)

> Когда супермаркет закрывается в 22:00, вход запирают, а кассиры обслуживают всех, кто уже внутри. Свет гаснет только
> после последнего чека. Никто не вырубает рубильник ровно в десять (`SIGKILL`). И «есть ли в здании электричество?»
> (`/healthz`) — это не то же самое, что «можно ли заходить новым покупателям?» (`/readyz`). Где сравнение не работает:
> магазин закрывается по расписанию, и делают это люди, которые оглядываются вокруг. `SIGTERM` может прийти в любую
> секунду, и оглядеться некому.

## 4. Сломайте

**Остановитесь мгновенно.** В `serve` напишите `std::process::exit(0);` вместо `stopping.cancel();` и повторите опыт с
половиной показания:

```text
curl: (52) Empty reply from server
```

Клиент не знает, сохранено ли его показание. Придётся отправить ещё раз, и это безопасно только потому, что ваш `POST`
может принять то же показание дважды.

**Поменяйте слои местами.** Поставьте журнал *внутрь* ограничений:

```rust
    let routes = routes.layer(middleware::from_fn_with_state(state.clone(), watch::observe));
    limits(routes, timeout).with_state(state)
```

Запустите с `METERBOOK__TIMEOUT_SECONDS=1` и снова отправьте половину показания. Клиент получит 503, а в журнале об этом
ни строки. Ограничение времени бросило и обработчик, *и* журнал вокруг него. Всё по-прежнему компилируется, просто
сервис перестал видеть худшие свои запросы. При правильном порядке в журнале есть:

```text
{"timestamp":"...","level":"INFO","fields":{"message":"request","method":"POST","path":"/readings","status":503,"millis":1003},...}
```

## Страница на плохую ночь

Однажды сервис сломается, когда вас нет рядом или когда вы сонные. Напишите заранее одну страницу (её называют
*runbook*) и держите рядом с кодом:

```text
# Meterbook: когда не работает

Запуск:     METERBOOK__DATABASE=<файл> server serve
Жив?        curl http://127.0.0.1:3000/healthz    нет: перезапустить
Готов?      curl http://127.0.0.1:3000/readyz     no database: проверить диск и файл базы
Ошибки?     искать в журнале "level":"ERROR"
Стоп:       Ctrl+C или SIGTERM, дождаться «stopped»
Назад:      запустить предыдущую программу; база остаётся
Кому:       <имя и как с ним связаться>
```

Каждую команду на этой странице нужно хоть раз выполнить самому. После каждой поломки исправьте в ней то, что не помогло.

## Короткие правила

- Настройки читайте один раз, на старте. Нет: безопасное значение по умолчанию. Неверно: остановитесь и назовите
  переменную.
- `127.0.0.1` отвечает только вашей машине, `0.0.0.0` — всем, кто до неё доберётся. Второе выбирайте осознанно.
- Факты записывайте в журнал полями. Никогда не пишите туда ключи, пароли и целые тела запросов.
- Жив: поможет ли перезапуск? Готов: можно ли отправлять запросы?
- У каждого тела, каждого ожидания и каждой очереди есть предел.
- На `SIGTERM`: ничего нового, доделать открытое, закрыть базу, завершиться.
- Не делайте меткой метрики то, что ввёл пользователь: каждое новое значение создаёт новый временной ряд, и так без
  конца.

## 5. Ваша очередь

Семь задач в [`code/src/lib.rs`](code/src/lib.rs): служба поддержки, которая выдаёт пронумерованные талоны. Её
настройки, тема, которую ввёл незнакомец, очередь с пределом, два вопроса о работоспособности, счётчики для многих
потоков и остановка с крайним сроком.

```bash
cargo test -p service -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- Если за балансировщиком работает несколько копий сервиса, он не сразу заметит, что одна уже не готова. Тогда сначала
  отвечают «не готов», ждут несколько секунд и только потом перестают принимать новые соединения.
- Ограничение времени действует с момента, когда запустился обработчик. Клиент, который не дошлёт даже заголовки, всё
  равно может держать соединение открытым, а с ним и остановку. Об этом позаботится прокси перед сервисом или, в конце
  концов, `SIGKILL`.
- Настоящие сервисы берут для метрик готовый крейт. Он измеряет ещё и то, сколько запросы длятся, а не только сколько
  их.
