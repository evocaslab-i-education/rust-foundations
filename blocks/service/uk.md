# Сервіс для реальних користувачів

> **Спочатку потрібно:** [Бекенд](../backend/uk.md), [Конкурентність і async](../concurrency/uk.md).

Ваш сервер працює, поки ви сидите поруч. *Сервіс* працює, поки ви спите. Тоді в термінал ніхто не дивиться, запускає програму
хтось інший, а одного дня її доведеться зупинити посеред запиту.

**Коротко:** програма перевіряє налаштування на старті, пише в журнал рядок про кожен запит, каже, чи вона працездатна, не
приймає нічого безмежного й зупиняється, не гублячи роботи.

**Нове тут:** змінні середовища як налаштування, `tracing`, middleware, перевірки працездатності, лічильники, обмеження, чиста
зупинка.

## 1. Запустіть

```bash
mkdir -p target
export METERBOOK__DATABASE=target/service.db
cargo run -p service -- import blocks/service/code/data/readings.txt
cargo run -p service -- serve
```

`export` задає змінну для всіх програм, які ви запустите з цього термінала. У PowerShell це
`$env:METERBOOK__DATABASE = "target/service.db"`. У другому терміналі:

```bash
curl http://127.0.0.1:3000/report
curl http://127.0.0.1:3000/readyz
curl http://127.0.0.1:3000/metrics
```

`/readyz` відповідає `ready`. Тепер погляньте на перший термінал. Там рядок про кожен запит (тут його скорочено):

```text
{"timestamp":"...","level":"INFO","fields":{"message":"request","method":"GET","path":"/report","status":200,"millis":0},...}
```

Зупиніть сервер через Ctrl+C. Він скаже `stopping: finishing the open requests`, а потім `stopped`.

## 2. Передбачте

Два запитання. Спершу запишіть свої відповіді.

1. Що буде, якщо в налаштуванні нісенітниця? `METERBOOK__TIMEOUT_SECONDS=soon cargo run -p service -- serve`
2. Хтось надіслав половину показника, і тут ви натискаєте Ctrl+C. Чи пропаде показник?

Друге можна перевірити. Знову запустіть сервер, наберіть це в другому терміналі й за три секунди встигніть натиснути Ctrl+C у
першому:

```bash
(printf '{"day":"2026-05-31",'; sleep 3; printf '"value":60}') | curl -X POST -H 'content-type: application/json' -T - http://127.0.0.1:3000/readings
```

<details>
<summary>Відповіді</summary>

Перший сервер узагалі не запуститься й назве, що не так:

```text
error: METERBOOK__TIMEOUT_SECONDS is `soon`, expected a number from 1 to 60
```

Другий дочекається решти, збереже показник, відповість і лише тоді завершиться:

```text
{"day":"2026-05-31","value":60,"new":false}
```

Якщо звернутися до сервера впродовж цих трьох секунд, відповіді не буде: нових з'єднань він уже не приймає.

</details>

## 3. Зберіть

Далі в сервері свого `meterbook`.

```bash
cargo add tokio@1.54.2 --no-default-features --features io-util,macros,net,rt-multi-thread,signal,time
cargo add tokio-util@0.7.20 --no-default-features
cargo add tower-http@0.7.0 --no-default-features --features timeout
cargo add tracing@0.1.45
cargo add tracing-subscriber@0.3.24 --no-default-features --features env-filter,fmt,json,std
```

### Крок 1: налаштування, перевірені на старті

Яка адреса, яка база, скільки може тривати запит — на кожній машині це різне, тож у коді такому не місце. Сервіси отримують ці
значення у *змінних середовища*. Новий файл, `src/bin/server/settings.rs`:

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

- **«Немає» і «хибне» — різні випадки.** Для відсутньої змінної є безпечне типове значення. Хибне значення зупиняє програму. Якби
  воно мовчки ставало типовим, ви шукали б помилку годинами.
- **Усе читається один раз.** Помилка вилізе на старті, поки ви дивитеся, а не вночі.
- `read` не питає середовище сам, а приймає функцію. Тест дає йому замикання. Середовище спільне для всіх тестів, тож зміна в
  одному завадила б іншим.
- Назви починаються з назви програми. Просте `TIMEOUT` може вже щось означати для іншої.

У `main.rs` (з `mod settings;` і `use settings::Settings;`) функція `run` спершу читає налаштування, тож база вже не аргумент:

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

`import` і `serve` приймають `&settings`. В умові `if watch::is_ready(..)` теж можна чекати через `.await`; саму функцію ви
напишете в кроці 3.

### Крок 2: журнал, який прочитає програма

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

Для всього, що сервіс розповідає про себе, `tracing` замінює `println!`. Кожен запис має рівень (`error`, `warn`, `info`, `debug`,
`trace`) і *поля*, а `.json()` пише по одному об'єкту JSON на рядок. Тож можна спитати: «усі запити з кодом 500 після дев'ятої».
Рівень задає змінна `RUST_LOG`; без неї діє `info`.

В `ApiError` замість `eprintln!` тепер:

```rust
                tracing::error!(%error, "a request failed");
```

`%error` — це поле з назвою `error`, записане через `Display`; `?error` узяло б `Debug`.

Тепер запити ділять не лише пул. У `main.rs`:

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

В обробниках `State(pool): State<SqlitePool>` стає `State(app): State<App>`, а `&pool` стає `&app.pool`. (Якщо ваш сервер уже
перевіряє ключі, так само зміняться два його `impl FromRequestParts<SqlitePool>`: на `impl FromRequestParts<App>`.)

Кожен обробник міг би сам писати свій рядок у журнал, і колись хтось про це забув би. *Middleware* працює навколо всіх
обробників. З нього починається файл `watch.rs` (додайте `mod watch;` у `main.rs`):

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

`next.run(request).await` викликає решту, тобто обробник. До цього рядка ви бачите запит, після нього — відповідь. `fetch_add` — це
атомарне «прочитати, додати, записати», тож жоден запит не загубиться, навіть коли їх багато водночас.

**У журнал іде шлях, але не рядок запиту, не заголовки й не тіло.** Там подорожують паролі й ключі. Що раз потрапило в журнал, те
важко звідти прибрати.

### Крок 3: «як ви почуваєтеся?»

Ніхто не дивиться на ваш сервіс весь час, але машина може питати його кожні кілька секунд. Запитань у неї два, і вони різні:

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

- **Живий?** (`/healthz`) Якщо ні, процес *перезапускають*. Тому про базу тут не питають: якщо не працює вона, перезапуск вашого
  сервісу не допоможе, а лише додасть клопоту.
- **Готовий?** (`/readyz`) Якщо ні, сервіс якийсь час *не отримує нових запитів*, і ніхто його не перезапускає.
- **Метрики** (`/metrics`) — це числа в часі: скільки запитів, скільки збоїв. Prometheus — програма, яка збирає їх і малює криві.

Машина без `curl` теж може спитати, і то тією самою програмою: `server healthcheck`.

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

### Крок 4: нічого без обмежень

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

- Тіло, більше за 4 КіБ, отримає 413. Інакше хтось міг би заповнити вам пам'ять.
- Хто не дочекався відповіді за `timeout`, отримає 503, а обробник буде кинуто на його `.await`. Шкоди від цього немає:
  транзакція без `commit` скасовується.
- **Останній `.layer` — зовнішній.** Журнал обгортає обмеження, тож бачить і те, що вони відхилили.

### Крок 5: зупинитися, не гублячи роботи

Коли сервіс зупиняють або замінюють новою версією, процес спершу отримує сигнал `SIGTERM`: «будь ласка, завершуйся». Якщо за
якийсь час він ще живий (10 секунд у Docker, 30 у Kubernetes), приходить `SIGKILL`, а від нього відмовитися не можна.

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

- `CancellationToken` ви знаєте з власних задач. Тут одна задача чекає на сигнал, а дізнаються про нього всі, хто має клон
  токена: і axum, і `/readyz`.
- `with_graceful_shutdown` не приймає нових з'єднань і чекає на відкриті запити. Вони закінчаться, бо в кроці 4 отримали межу.
- `#[cfg(unix)]` компілює частину коду лише для Linux і macOS; у Windows немає `SIGTERM`.

Початок `main.rs` тепер такий (якщо ваш сервер перевіряє ключі, залиште і їхні рядки `mod` та `use`):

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

[Як сервіс зупиняється після `SIGTERM`](pictures.yaml#shutdown)

> Коли супермаркет закривається о 22:00, охоронець зачиняє вхід, а касири обслуговують усіх, хто вже всередині. Світло гасне лише
> після останнього чека. Ніхто не вибиває рубильник рівно о десятій (`SIGKILL`). І «чи є в будівлі електрика?» (`/healthz`) — це не
> те саме, що «чи можна заходити новим покупцям?» (`/readyz`). Де порівняння не працює: магазин закривається за розкладом, і роблять
> це люди, які озираються навколо. `SIGTERM` може прийти будь-якої секунди, і озирнутися нікому.

## 4. Зламайте

**Зупиніться миттєво.** У `serve` напишіть `std::process::exit(0);` замість `stopping.cancel();` і повторіть дослід із половиною
показника:

```text
curl: (52) Empty reply from server
```

Клієнт не знає, чи збережено його показник. Доведеться надіслати ще раз, і це безпечно лише тому, що ваш `POST` може прийняти той
самий показник двічі.

**Поміняйте шари місцями.** Поставте журнал *усередину* обмежень:

```rust
    let routes = routes.layer(middleware::from_fn_with_state(state.clone(), watch::observe));
    limits(routes, timeout).with_state(state)
```

Запустіть із `METERBOOK__TIMEOUT_SECONDS=1` і знову надішліть половину показника. Клієнт отримає 503, а в журналі про це ні рядка.
Обмеження часу кинуло і обробник, *і* журнал навколо нього. Усе далі компілюється, просто сервіс перестав бачити найгірші свої
запити. За правильного порядку в журналі є:

```text
{"timestamp":"...","level":"INFO","fields":{"message":"request","method":"POST","path":"/readings","status":503,"millis":1003},...}
```

## Сторінка на лиху ніч

Одного разу сервіс зламається, коли вас немає поруч або коли ви сонні. Напишіть заздалегідь одну сторінку (її звуть
*runbook*) і тримайте поруч із кодом:

```text
# Meterbook: коли не працює

Запуск:    METERBOOK__DATABASE=<файл> server serve
Живий?     curl http://127.0.0.1:3000/healthz    ні: перезапустити
Готовий?    curl http://127.0.0.1:3000/readyz     no database: перевірити диск і файл бази
Помилки?    шукати в журналі "level":"ERROR"
Зупинка:    Ctrl+C або SIGTERM, дочекатися «stopped»
Назад:     запустити попередню програму; база лишається
Кому:       <ім'я та як з ним зв'язатися>
```

Кожну команду на цій сторінці треба хоч раз виконати самому. Після кожної поломки виправте в ній те, що не допомогло.

## Короткі правила

- Налаштування читайте один раз, на старті. Немає: безпечне типове значення. Хибне: зупиніться й назвіть змінну.
- `127.0.0.1` відповідає лише вашій машині, `0.0.0.0` — усім, хто до неї дістанеться. Друге вибирайте свідомо.
- Факти записуйте в журнал полями. Ніколи не пишіть туди ключів, паролів і цілих тіл запитів.
- Живий: чи допоможе перезапуск? Готовий: чи можна надсилати запити?
- Кожне тіло, кожне чекання й кожна черга мають межу.
- На `SIGTERM`: нічого нового, доробити відкрите, закрити базу, завершитися.
- Не робіть міткою метрики те, що ввів користувач: кожне нове значення створює новий часовий ряд, і так без кінця.

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): служба підтримки, яка видає пронумеровані талони. Її налаштування, тема, яку ввів
незнайомець, черга з межею, два запитання про працездатність, лічильники для багатьох потоків і зупинка з крайнім терміном.

```bash
cargo test -p service -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- Якщо за балансувальником працює кілька копій сервісу, він не одразу помітить, що одна вже не готова. Тоді спершу відповідають «не
  готовий», чекають кілька секунд і лише потім перестають приймати нові з'єднання.
- Обмеження часу діє від миті, коли запустився обробник. Клієнт, який не дошле навіть заголовків, усе одно може тримати
  з'єднання відкритим, а з ним і зупинку. Про це подбає проксі перед сервісом або, врешті, `SIGKILL`.
- Справжні сервіси беруть для метрик готовий крейт. Він міряє ще й те, скільки запити тривають, а не лише скільки їх.
