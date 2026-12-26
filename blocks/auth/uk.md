# Кому що можна

> **Спочатку потрібно:** [Бекенд](../backend/uk.md), [Конкурентність і async](../concurrency/uk.md).

Досі ваш сервер відповідав усім, хто до нього дістанеться. На власному комп'ютері це нормально. Та щойно до нього
дістаються інші машини, будь-хто може дізнатися, коли ви вдома, і надіслати неправдиві показники.

**Коротко:** кожен запит приносить таємний ключ. Сервер зберігає лише його відбиток. Обробник вимагає *перевіреного* клієнта як
аргумент, тож без доброго ключа він навіть не запуститься.

**Нове тут:** випадкові ключі, SHA-256 та Argon2, власний екстрактор для axum, 401 і 403, вхід, який закінчується сам.

Цей блок необов'язковий. Беріть його, коли до вашого сервера може дістатися хтось, крім вас.

## 1. Запустіть

Створіть базу з показниками й ключ для екрана, якому можна лише читати:

```bash
mkdir -p target
cargo run -p auth -- target/auth.db import blocks/auth/code/data/readings.txt
cargo run -p auth -- target/auth.db add-key display read
```

```text
mb_7e32...75cd
Keep it now: it is not stored and cannot be shown again.
```

Ваш ключ інший і довший: 64 символи після `mb_`. Скопіюйте його. Тоді запустіть сервер:

```bash
cargo run -p auth -- target/auth.db serve
```

У другому терміналі спершу без ключа, потім зі своїм:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report -H 'authorization: Bearer mb_...'
```

Перший запит отримає `a valid key is needed (401)`, другий — звіт.

## 2. Передбачте

Ключем екрана можна лише читати. Що відповість сервер, якщо надіслати з ним показник: 401, 403 чи 201? І що ви знайдете, якщо
пошукаєте свій ключ у файлі `target/auth.db`?

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'authorization: Bearer mb_...' -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
```

<details>
<summary>Відповіді</summary>

```text
this key may only read (403)
```

401 означає «я не знаю, хто ви», 403 — «я вас знаю, і вам цього не можна». Після 401 може допомогти інший ключ, після 403 та сама
людина завжди почує «ні».

Ключа у файлі ви не знайдете. Хто вкраде базу, той із нею не ввійде.

</details>

## 3. Зберіть

Далі в сервері свого `meterbook`.

```bash
cargo add sha2@0.11.3 --no-default-features
cargo add getrandom@0.4.4
cargo add argon2@0.6.0
```

### Крок 1: ключ, якого ви не зберігаєте

Нова міграція, `migrations/0002_keys.sql`:

```sql
CREATE TABLE keys (
    digest BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    may_write BOOLEAN NOT NULL,
    expires_at INTEGER
);
```

У `store.rs` тип `StoreError` отримує ще один варіант, `Secret(String)`, а його `Display` такий рядок:

```rust
            StoreError::Secret(text) => write!(f, "a secret failed: {text}"),
```

Далі новий файл, `keys.rs`:

```rust
//! Keys that open the server. The database knows only their digests.

use std::fmt::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};
use sqlx::{FromRow, SqlitePool};

use crate::store::StoreError;

/// A secret: whoever has it may come in. It is shown once and never stored.
pub struct Token(String);

impl Token {
    /// 32 random bytes from the operating system, written as text.
    pub fn new() -> Result<Token, StoreError> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|error| StoreError::Secret(error.to_string()))?;
        let mut text = String::from("mb_");
        for byte in bytes {
            // Writing into a `String` cannot fail.
            let _ = write!(text, "{byte:02x}");
        }
        Ok(Token(text))
    }

    /// The token in an `Authorization` header: `Bearer mb_...`.
    pub fn from_header(header: &str) -> Option<Token> {
        let (scheme, token) = header.split_once(' ')?;
        scheme
            .eq_ignore_ascii_case("bearer")
            .then(|| Token(token.trim().to_string()))
    }

    /// The text itself. Call this only to hand the token over to its owner.
    pub fn reveal(&self) -> &str {
        &self.0
    }

    /// What the database may know: from this nobody gets back to the token.
    fn digest(&self) -> Vec<u8> {
        Sha256::digest(self.0.as_bytes()).to_vec()
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Token(hidden)")
    }
}
```

- **Випадковість дає операційна система.** 32 байти — це стільки можливостей, що вгадати ключ не вдасться нікому й ніколи.
  Лічильник, час або генератор зі сталим початком угадати можна.
- `{byte:02x}` записує байт двома шістнадцятковими цифрами.
- **SHA-256** робить *відбиток* (digest): для того самого тексту завжди ті самі 32 байти, а від відбитка до тексту дороги назад
  немає.
- `Debug` написано вручну. Навіть якщо токен потрапить у журнал, там буде лише `Token(hidden)`. Єдиний шлях до тексту
  називається `reveal`, тож його легко знайти пошуком у коді.

```rust
/// Somebody whose key we have checked.
#[derive(Debug, PartialEq, FromRow)]
pub struct Caller {
    pub name: String,
    pub may_write: bool,
}

/// Seconds since 1970.
pub fn now() -> i64 {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
}

/// Make a key for `caller`. `expires_at` is `None` for a key that is good until it is taken back.
pub async fn give(
    pool: &SqlitePool,
    caller: &Caller,
    expires_at: Option<i64>,
) -> Result<Token, StoreError> {
    let token = Token::new()?;
    sqlx::query("INSERT INTO keys (digest, name, may_write, expires_at) VALUES (?, ?, ?, ?)")
        .bind(token.digest())
        .bind(&caller.name)
        .bind(caller.may_write)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(token)
}

/// Whose key is this? `None` if nobody has it, if it was taken back or is too old.
pub async fn check(pool: &SqlitePool, token: &Token) -> Result<Option<Caller>, StoreError> {
    let caller = sqlx::query_as(
        "SELECT name, may_write FROM keys
         WHERE digest = ? AND (expires_at IS NULL OR expires_at > ?)",
    )
    .bind(token.digest())
    .bind(now())
    .fetch_optional(pool)
    .await?;
    Ok(caller)
}

/// Take back all keys of `name`. Returns how many there were.
pub async fn take_back(pool: &SqlitePool, name: &str) -> Result<u64, StoreError> {
    let done = sqlx::query("DELETE FROM keys WHERE name = ?")
        .bind(name)
        .execute(pool)
        .await?;
    Ok(done.rows_affected())
}
```

- `Option` в `expires_at`: ключ пристрою кінця не має, а вхід людини матиме.
- `check` шукає *відбиток*. Тож хоч би скільки тривало порівняння, про сам ключ воно нічого не скаже.
- Невідомий ключ, застарілий і відкликаний однаково дають `None`. Чужинець не дізнається, що саме було не так.

У `main.rs`, із `mod keys;` і `use keys::{Caller, Token};`, дві команди:

```rust
/// Make a key that is good until it is taken back, and show it once.
async fn add_key(database: &str, name: &str, may_write: bool) -> Result<(), StoreError> {
    let pool = store::open(database).await?;
    let caller = Caller {
        name: name.to_string(),
        may_write,
    };
    let token = keys::give(&pool, &caller, None).await?;
    println!("{}", token.reveal());
    eprintln!("Keep it now: it is not stored and cannot be shown again.");
    Ok(())
}

async fn take_back(database: &str, name: &str) -> Result<(), StoreError> {
    let pool = store::open(database).await?;
    println!("{} taken back", keys::take_back(&pool, name).await?);
    Ok(())
}
```

```rust
        [database, "add-key", name, how @ ("read" | "write")] => {
            add_key(database, name, how == "write")
                .await
                .map_err(|error| stop(&error))
        }
        [database, "take-back", name] => take_back(database, name)
            .await
            .map_err(|error| stop(&error)),
```

`how @ ("read" | "write")` збігається з одним із двох слів і зберігає його під назвою `how`.

### Крок 2: обробник, який вимагає клієнта

`ApiError` отримує варіанти `WhoAreYou` і `ReadOnly`, а сам тип стає `pub`. У його `into_response`:

```rust
            ApiError::WhoAreYou => {
                let hint = [(header::WWW_AUTHENTICATE, "Bearer")];
                return (StatusCode::UNAUTHORIZED, hint, "a valid key is needed").into_response();
            }
            ApiError::ReadOnly => (StatusCode::FORBIDDEN, "this key may only read".to_string()),
```

Екстрактори ви вже знаєте: `State(pool)` і `Json(input)` дістають щось із запиту, перш ніж запуститься обробник. Тепер напишіть
власний:

```rust
/// A handler that takes a `Caller` runs only for somebody with a good key.
impl FromRequestParts<SqlitePool> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &SqlitePool,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(Token::from_header)
            .ok_or(ApiError::WhoAreYou)?;
        keys::check(pool, &token).await?.ok_or(ApiError::WhoAreYou)
    }
}
```

Імпорти: `axum::extract::FromRequestParts`, `axum::http::request::Parts` і `axum::http::header`. Тепер обробнику досить сказати, що
йому потрібен клієнт:

```rust
async fn get_report(_caller: Caller, State(pool): State<SqlitePool>) -> Result<String, ApiError> {
```

Зробіть те саме в `get_readings`. Якщо ключ недобрий, axum надсилає `Rejection`, а обробника не викликає взагалі. Це вже знайома
думка «розбирай, а не лише перевіряй»: **хто тримає `Caller`, того перевірено.**

### Крок 3: читати — не те саме, що писати

```rust
/// Somebody who may also write.
struct Writer(Caller);

impl FromRequestParts<SqlitePool> for Writer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        pool: &SqlitePool,
    ) -> Result<Self, Self::Rejection> {
        let caller = Caller::from_request_parts(parts, pool).await?;
        if caller.may_write {
            Ok(Writer(caller))
        } else {
            Err(ApiError::ReadOnly)
        }
    }
}
```

Перший аргумент `add_reading` тепер `Writer(caller): Writer`, а коли показник додано:

```rust
    let status = match store::put(&pool, &reading).await? {
        Stored::Added => {
            println!("{} added the reading of {}", caller.name, reading.day);
            StatusCode::CREATED
        }
        Stored::AlreadyThere => StatusCode::OK,
    };
```

Колись ви захочете дізнатися, хто надіслав хибне значення. Тому записуйте в журнал *назву* ключа. Самому ключу в журналі не
місце.

### Крок 4: входить людина

Людина не запам'ятає 64 випадкові символи. У неї є пароль, а паролі вгадують: люди беруть звичайні слова й користуються ними
всюди. Злодій із вашою базою перебирав би мільйони паролів до кожного відбитка, а SHA-256 створено швидким. Тож паролям потрібен
хеш, **повільний навмисно**: Argon2.

`migrations/0003_people.sql`:

```sql
CREATE TABLE people (
    name TEXT PRIMARY KEY NOT NULL,
    password_hash TEXT NOT NULL
);
```

`people.rs`:

```rust
//! People and their passwords.

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use sqlx::SqlitePool;

use crate::keys::{Caller, Token, give, now, take_back};
use crate::store::StoreError;

/// The shortest password we take.
pub const SHORTEST: usize = 15;
/// How long a login is good: eight hours.
pub const SESSION_SECONDS: i64 = 8 * 60 * 60;

fn secret(error: &impl ToString) -> StoreError {
    StoreError::Secret(error.to_string())
}

/// A slow hash with a random salt. The text also holds the salt and the settings.
fn hash(password: &str) -> Result<String, StoreError> {
    let hash = Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|error| secret(&error))?;
    Ok(hash.to_string())
}

/// Is this the password from which `stored` was made?
fn matches(password: &str, stored: &str) -> Result<bool, StoreError> {
    let stored = PasswordHash::new(stored).map_err(|error| secret(&error))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &stored)
        .is_ok())
}

/// Add a person, or give them a new password. Then the keys they had are good no more.
pub async fn add(pool: &SqlitePool, name: &str, password: &str) -> Result<(), StoreError> {
    sqlx::query(
        "INSERT INTO people (name, password_hash) VALUES (?, ?)
         ON CONFLICT (name) DO UPDATE SET password_hash = excluded.password_hash",
    )
    .bind(name)
    .bind(hash(password)?)
    .execute(pool)
    .await?;
    take_back(pool, name).await?;
    Ok(())
}

/// A key for some hours if the password is right. `None` does not say what was wrong.
pub async fn login(
    pool: &SqlitePool,
    name: &str,
    password: String,
) -> Result<Option<Token>, StoreError> {
    let stored: Option<String> =
        sqlx::query_scalar("SELECT password_hash FROM people WHERE name = ?")
            .bind(name)
            .fetch_optional(pool)
            .await?;
    // The hash is slow on purpose, so it must not hold up the other tasks.
    let right = tokio::task::spawn_blocking(move || match stored {
        Some(stored) => matches(&password, &stored),
        // The same work for a name that we do not know: the time must not give it away.
        None => hash(&password).map(|_| false),
    })
    .await
    .map_err(|error| secret(&error))??;
    if !right {
        return Ok(None);
    }
    let caller = Caller {
        name: name.to_string(),
        may_write: true,
    };
    let token = give(pool, &caller, Some(now() + SESSION_SECONDS)).await?;
    Ok(Some(token))
}
```

- `hash_password` додає випадкову *сіль*, тож у двох людей з однаковим паролем тексти різні. Сіль і налаштування теж записано в
  цьому тексті, тому `verify_password` більше нічого не потребує.
- Argon2 потрібен час і близько 19 МіБ пам'яті. `spawn_blocking` переносить цю роботу з потоків, на яких живуть задачі.
- **Невідоме ім'я коштує стільки ж роботи, як і хибний пароль**, і отримує ту саму відповідь. Інакше будь-хто дізнався б, у кого
  є обліковий запис.
- Після входу людина отримує такий самий ключ, як і всі, лише з кінцем. Тож решта сервера не змінюється. Новий пароль відкликає
  старі ключі.

У `main.rs` маршрут, який не вимагає клієнта, а в `ApiError` варіант `LoginFailed` із кодом 401 і текстом
`the name or the password is wrong`:

```rust
/// What a person sends to log in. No `Debug`: a password must not get into a log.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Login {
    name: String,
    password: String,
}

/// The new key, and for how many seconds it is good.
#[derive(Serialize)]
struct Session {
    token: String,
    seconds: i64,
}

async fn login(
    State(pool): State<SqlitePool>,
    Json(input): Json<Login>,
) -> Result<Json<Session>, ApiError> {
    let token = people::login(&pool, &input.name, input.password)
        .await?
        .ok_or(ApiError::LoginFailed)?;
    Ok(Json(Session {
        token: token.reveal().to_string(),
        seconds: people::SESSION_SECONDS,
    }))
}
```

```rust
        .route("/login", post(login))
```

І команда, яка додає людину:

```rust
/// The password comes from the input and not from the command, which the shell would remember.
async fn add_person(database: &str, name: &str) -> Result<(), Stop> {
    eprintln!("password for {name}:");
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|error| (format!("cannot read the password: {error}"), 1))?;
    let password = line.trim_end_matches(['\r', '\n']);
    if password.chars().count() < people::SHORTEST {
        let message = format!("a password needs at least {} characters", people::SHORTEST);
        return Err((message, 2));
    }
    let pool = store::open(database).await.map_err(|error| stop(&error))?;
    people::add(&pool, name, password)
        .await
        .map_err(|error| stop(&error))?;
    println!("{name} may log in");
    Ok(())
}
```

```rust
        [database, "add-person", name] => add_person(database, name).await,
```

```bash
cargo run --bin server -- readings.db add-person ada
cargo run --bin server -- readings.db serve
```

```bash
curl http://127.0.0.1:3000/login -H 'content-type: application/json' -d '{"name":"ada","password":"correct horse battery"}'
```

```text
{"token":"mb_01d8...5132","seconds":28800}
```

[Що проходить запит, перш ніж запуститься обробник](pictures.yaml#checks)

> У готелі ви один раз показуєте паспорт на рецепції (вхід) і отримуєте картку-ключ. Картка відчиняє ваш номер і басейн, але не
> кухню (403). Опівдні останнього дня вона перестає працювати, а якщо ви її загубите, рецепція її заблокує. Де порівняння не
> працює: зникнення картки ви помітите. Ключ із тексту можна скопіювати, а ваш лишиться у вас. Тому ключі мають кінець, і тому їх
> треба вміти відкликати.

## 4. Зламайте

**Забудьте про клієнта.** Приберіть `_caller: Caller,` з `get_report`. Усе компілюється, а звіт відкрито всім. Компілятор
перевіряє те, чого ви вимагаєте, а про забуте він не знає. Тому окремий тест обходить усі маршрути без ключа,
`no_route_answers_without_a_key` у [`code/src/main.rs`](code/src/main.rs):

```text
assertion `left == right` failed: GET /report with None: nothing to compare yet
  left: 200
 right: 401
```

**Видайте невідоме ім'я.** У `login` поверніть `None => Ok(false)`, нічого не хешуючи. І подивіться на час:

```bash
curl -w ' %{time_total}\n' http://127.0.0.1:3000/login -H 'content-type: application/json' -d '{"name":"alan","password":"wrong horse battery"}'
```

```text
alan: the name or the password is wrong 0.002061
ada:  the name or the password is wrong 0.426044
```

Відповіді однакові, а час ні. (Програма, зібрана з `--release`, швидша, але різниця лишається.)

**Запишіть токен у журнал.** `println!("{token:?}")` виведе `Token(hidden)`. А `println!("{token}")` навіть не скомпілюється, бо в `Token`
немає `Display`.

## Короткі правила

- Ключі: випадкові, від операційної системи. База отримує відбиток, власник бачить ключ один раз.
- Паролі: Argon2, ніколи SHA-256 і ніколи власний винахід. Щонайменше 15 символів і жодних вимог про спеціальні знаки.
- Усе, що відчиняє двері, має кінець, або його можна відкликати.
- 401: хто ви? 403: вам не можна. На будь-який невдалий вхід та сама відповідь і та сама робота.
- Питайте не лише, *хто* це, а й *чия* це річ. Якщо хтось змінить номер в адресі, він не має побачити чужих даних. Тоді
  відповідайте 404, ніби цього немає.
- У журналі імена, ніколи ключі чи паролі.
- **Ключі й паролі подорожують лише через HTTPS.** У звичайному HTTP їх прочитає кожен на шляху. Зазвичай про це дбає проксі перед
  сервером.
- Обмежуйте невдалі спроби входу. Цей сервер такого ще не вміє; про це вправи 6 і 7. До того не виставляйте його у відкритий
  інтернет.

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): поштомати, з яких люди забирають посилки. Код, якого ніхто не має побачити,
заголовок, відбиток, хто яку посилку може бачити й забрати, і пауза після трьох хибних кодів.

```bash
cargo test -p auth -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- У браузері вхід зазвичай подорожує в cookie з `HttpOnly`, `Secure` і `SameSite`, щоб скрипти на сторінці не могли його
  прочитати.
- Для більших сервісів є готовий вхід (OpenID Connect) і ключі доступу (passkeys), після яких немає пароля, який можна вкрасти.
