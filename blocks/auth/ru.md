# Кому что можно

> **Сначала нужно:** Бэкенд, Конкурентность и async.

До сих пор ваш сервер отвечал всем, кто до него доберётся. На собственном компьютере это нормально. Но как только до
него добираются другие машины, кто угодно может узнать, когда вы дома, и прислать ложные показания.

**Коротко:** каждый запрос приносит секретный ключ. Сервер хранит только его отпечаток. Обработчик требует
*проверенного* клиента как аргумент, поэтому без годного ключа он даже не запустится.

**Новое здесь:** случайные ключи, SHA-256 и Argon2, собственный экстрактор для axum, 401 и 403, вход, который
заканчивается сам.

Этот блок необязательный. Берите его, когда до вашего сервера может добраться кто-то, кроме вас.

## 1. Запустите

Создайте базу с показаниями и ключ для экрана, которому можно только читать:

```bash
mkdir -p target
cargo run -p auth -- target/auth.db import blocks/auth/code/data/readings.txt
cargo run -p auth -- target/auth.db add-key display read
```

```text
mb_7e32...75cd
Keep it now: it is not stored and cannot be shown again.
```

Ваш ключ другой и длиннее: 64 символа после `mb_`. Скопируйте его. Затем запустите сервер:

```bash
cargo run -p auth -- target/auth.db serve
```

Во втором терминале сначала без ключа, потом со своим:

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/report -H 'authorization: Bearer mb_...'
```

Первый запрос получит `a valid key is needed (401)`, второй — отчёт.

## 2. Предскажите

Ключом экрана можно только читать. Что ответит сервер, если отправить с ним показание: 401, 403 или 201? И что вы
найдёте, если поищете свой ключ в файле `target/auth.db`?

```bash
curl -w ' (%{http_code})\n' http://127.0.0.1:3000/readings -H 'authorization: Bearer mb_...' -H 'content-type: application/json' -d '{"day":"2026-05-31","value":60}'
```

<details>
<summary>Ответы</summary>

```text
this key may only read (403)
```

401 означает «я не знаю, кто вы», 403 — «я вас знаю, и вам этого нельзя». После 401 может помочь другой ключ, после 403
тот же человек всегда услышит «нет».

Ключа в файле вы не найдёте. Кто украдёт базу, тот с ней не войдёт.

</details>

## 3. Соберите

Продолжайте в сервере своего `meterbook`.

```bash
cargo add sha2@0.11.3 --no-default-features
cargo add getrandom@0.4.4
cargo add argon2@0.6.0
```

### Шаг 1: ключ, который вы не храните

Новая миграция, `migrations/0002_keys.sql`:

```sql
CREATE TABLE keys (
    digest BLOB PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    may_write BOOLEAN NOT NULL,
    expires_at INTEGER
);
```

В `store.rs` тип `StoreError` получает ещё один вариант, `Secret(String)`, а его `Display` — такую строку:

```rust
            StoreError::Secret(text) => write!(f, "a secret failed: {text}"),
```

Дальше новый файл, `keys.rs`:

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

- **Случайность даёт операционная система.** 32 байта — это столько возможностей, что угадать ключ не удастся никому и
  никогда. Счётчик, время или генератор с постоянным началом угадать можно.
- `{byte:02x}` записывает байт двумя шестнадцатеричными цифрами.
- **SHA-256** делает *отпечаток* (digest): для того же текста всегда те же 32 байта, а от отпечатка к тексту дороги
  назад нет.
- `Debug` написан вручную. Даже если токен попадёт в журнал, там будет только `Token(hidden)`. Единственный путь к
  тексту называется `reveal`, поэтому его легко найти поиском по коду.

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

- `Option` в `expires_at`: у ключа устройства конца нет, а у входа человека будет.
- `check` ищет *отпечаток*. Поэтому, сколько бы ни длилось сравнение, о самом ключе оно ничего не скажет.
- Неизвестный ключ, устаревший и отозванный одинаково дают `None`. Чужой не узнает, что именно было не так.

В `main.rs`, с `mod keys;` и `use keys::{Caller, Token};`, две команды:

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

`how @ ("read" | "write")` совпадает с одним из двух слов и сохраняет его под именем `how`.

### Шаг 2: обработчик, который требует клиента

`ApiError` получает варианты `WhoAreYou` и `ReadOnly`, а сам тип становится `pub`. В его `into_response`:

```rust
            ApiError::WhoAreYou => {
                let hint = [(header::WWW_AUTHENTICATE, "Bearer")];
                return (StatusCode::UNAUTHORIZED, hint, "a valid key is needed").into_response();
            }
            ApiError::ReadOnly => (StatusCode::FORBIDDEN, "this key may only read".to_string()),
```

Экстракторы вы уже знаете: `State(pool)` и `Json(input)` достают что-то из запроса, прежде чем запустится обработчик.
Теперь напишите свой:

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

Импорты: `axum::extract::FromRequestParts`, `axum::http::request::Parts` и `axum::http::header`. Теперь обработчику
достаточно сказать, что ему нужен клиент:

```rust
async fn get_report(_caller: Caller, State(pool): State<SqlitePool>) -> Result<String, ApiError> {
```

Сделайте то же самое в `get_readings`. Если ключ не годится, axum отправляет `Rejection`, а обработчик не вызывает
вообще. Это уже знакомая мысль «разбирай, а не только проверяй»: **у кого в руках `Caller`, тот проверен.**

### Шаг 3: читать — не то же самое, что писать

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

Первый аргумент `add_reading` теперь `Writer(caller): Writer`, а когда показание добавлено:

```rust
    let status = match store::put(&pool, &reading).await? {
        Stored::Added => {
            println!("{} added the reading of {}", caller.name, reading.day);
            StatusCode::CREATED
        }
        Stored::AlreadyThere => StatusCode::OK,
    };
```

Когда-нибудь вы захотите узнать, кто прислал неверное значение. Поэтому записывайте в журнал *имя* ключа. Самому ключу в
журнале не место.

### Шаг 4: входит человек

Человек не запомнит 64 случайных символа. У него есть пароль, а пароли угадывают: люди берут обычные слова и пользуются
ими везде. Вор с вашей базой перебирал бы миллионы паролей к каждому отпечатку, а SHA-256 создан быстрым. Поэтому
паролям нужен хеш, **медленный намеренно**: Argon2.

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

- `hash_password` добавляет случайную *соль*, поэтому у двух людей с одинаковым паролем тексты разные. Соль и настройки
  тоже записаны в этом тексте, поэтому `verify_password` больше ничего не нужно.
- Argon2 нужно время и около 19 МиБ памяти. `spawn_blocking` уносит эту работу с потоков, на которых живут задачи.
- **Неизвестное имя стоит столько же работы, сколько и неверный пароль**, и получает тот же ответ. Иначе кто угодно
  узнал бы, у кого есть учётная запись.
- После входа человек получает такой же ключ, как все, только с концом. Поэтому остальной сервер не меняется. Новый
  пароль отзывает старые ключи.

В `main.rs` маршрут, который не требует клиента, а в `ApiError` вариант `LoginFailed` с кодом 401 и текстом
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

И команда, которая добавляет человека:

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

[Что проходит запрос, прежде чем запустится обработчик](pictures.yaml#checks)

> В гостинице вы один раз показываете паспорт на стойке регистрации (вход) и получаете карту-ключ. Карта открывает ваш
> номер и бассейн, но не кухню (403). В полдень последнего дня она перестаёт работать, а если вы её потеряете, на стойке
> её заблокируют. Где сравнение не работает: пропажу карты вы заметите. Ключ из текста можно скопировать, а ваш
> останется у вас. Поэтому у ключей есть конец, и поэтому их нужно уметь отзывать.

## 4. Сломайте

**Забудьте о клиенте.** Уберите `_caller: Caller,` из `get_report`. Всё компилируется, а отчёт открыт всем. Компилятор
проверяет то, чего вы требуете, а о забытом он не знает. Поэтому отдельный тест обходит все маршруты без ключа,
`no_route_answers_without_a_key` в [`code/src/main.rs`](code/src/main.rs):

```text
assertion `left == right` failed: GET /report with None: nothing to compare yet
  left: 200
 right: 401
```

**Выдайте неизвестное имя.** В `login` верните `None => Ok(false)`, ничего не хешируя. И посмотрите на время:

```bash
curl -w ' %{time_total}\n' http://127.0.0.1:3000/login -H 'content-type: application/json' -d '{"name":"alan","password":"wrong horse battery"}'
```

```text
alan: the name or the password is wrong 0.002061
ada:  the name or the password is wrong 0.426044
```

Ответы одинаковые, а время нет. (Программа, собранная с `--release`, быстрее, но разница остаётся.)

**Запишите токен в журнал.** `println!("{token:?}")` выведет `Token(hidden)`. А `println!("{token}")` даже не
скомпилируется, потому что у `Token` нет `Display`.

## Короткие правила

- Ключи: случайные, от операционной системы. База получает отпечаток, владелец видит ключ один раз.
- Пароли: Argon2, никогда SHA-256 и никогда собственное изобретение. Не меньше 15 символов и никаких требований о
  специальных знаках.
- У всего, что открывает двери, есть конец, или его можно отозвать.
- 401: кто вы? 403: вам нельзя. На любой неудачный вход тот же ответ и та же работа.
- Спрашивайте не только, *кто* это, но и *чья* это вещь. Если кто-то изменит номер в адресе, он не должен увидеть чужих
  данных. Тогда отвечайте 404, как будто этого нет.
- В журнале имена, никогда ключи или пароли.
- **Ключи и пароли путешествуют только через HTTPS.** В обычном HTTP их прочитает каждый на пути. Обычно об этом
  заботится прокси перед сервером.
- Ограничивайте неудачные попытки входа. Этот сервер такого ещё не умеет; об этом упражнения 6 и 7. До этого не
  выставляйте его в открытый интернет.

## 5. Ваша очередь

Семь задач в [`code/src/lib.rs`](code/src/lib.rs): постаматы, из которых люди забирают посылки. Код, которого никто не
должен увидеть, заголовок, отпечаток, кто какую посылку может видеть и забрать, и пауза после трёх неверных кодов.

```bash
cargo test -p auth -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- В браузере вход обычно путешествует в cookie с `HttpOnly`, `Secure` и `SameSite`, чтобы скрипты на странице не могли
  его прочитать.
- Для более крупных сервисов есть готовый вход (OpenID Connect) и ключи доступа (passkeys), после которых нет пароля,
  который можно украсть.
