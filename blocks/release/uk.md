# Випуск без страху

> **Спочатку потрібно:** [Сервіс для реальних користувачів](../service/uk.md).

Ваш сервіс працює, і люди вже довірили йому свої дані. Тепер у вас є краща версія. Запустити її — одна команда. А якщо вона погана?
Програму замінити легко. Дані — ні.

**Коротко:** зробіть резервну копію й перевірте її, таблиці змінюйте, лише додаючи, а шлях назад випробуйте *до* того, як він знадобиться.

**Нове тут:** `VACUUM INTO`, перевірка резервної копії, друга міграція, два випуски на одній базі.

Цей блок необов'язковий. Візьміться за нього, перш ніж змінювати таблиці сервісу, яким користуються інші. *Випуск* (release) тут — це
версія, яку ви віддаєте людям, а не `--release` у Cargo.

## 1. Запустіть

Приклад — невелике сховище показників лічильника у двох випусках. Випуск 1 — це `old`, старий. Випуск 2 уміє ще й зберігати нотатку.
Обидва працюють із файлом `store.db`:

```bash
cargo run -q -p release --example old -- store.db 2026-01-04 1200
cargo run -q -p release --example old -- store.db 2026-01-18 1262
```

```text
release 1: 1 readings
release 1: 2 readings
```

Тепер переходимо на випуск 2, але спершу резервна копія:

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

## 2. Передбачте

Випуск 2 виявився поганим, і ви хочете повернути випуск 1.

1. Що скаже випуск 1, якщо зараз запустити його з `store.db`?
2. А якщо покласти `before.db` на місце `store.db`: чого тоді бракуватиме?

Перше спробуйте:

```bash
cargo run -q -p release --example old -- store.db
```

<details>
<summary>Відповіді</summary>

1. `Error: Migrate(VersionMissing(2))`. База вже бачила міграцію, якої випуск 1 не знає, тож він відмовляється запускатися. Шлях назад
   закрито, і ніхто цього не помітив, доки він не знадобився.
2. Показника за 1 лютого. Резервна копія повертає стан *на той час*. Усе, що записали пізніше, втрачено.

</details>

Перш ніж іти далі, видаліть обидва файли: `store.db` і `before.db`.

## 3. Зберіть

Ви напишете обидва випуски й відкриєте шлях назад. Для цього — окремий пакет:

```bash
cargo new store
cd store
cargo add sqlx@0.9.1 --no-default-features --features macros,migrate,runtime-tokio,sqlite
cargo add tokio@1.54.2 --no-default-features --features macros,rt-multi-thread
```

### Крок 1: випуск 1

Таблиця, у `migrations/0001_readings.sql`:

```sql
CREATE TABLE readings (
    day TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL CHECK (value >= 0)
);
```

`build.rs` поруч із `Cargo.toml`, як у вашому сервері:

```rust
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

І `src/main.rs`:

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

Зберіть його й збережіть готову програму під іншим іменем. Вона гратиме випуск, який уже в людей:

```bash
cargo build
cp target/debug/store old-store
./old-store my.db 2026-01-04 1200
./old-store my.db 2026-01-18 1262
```

### Крок 2: резервна копія і погляд у неї

Тепер `src/main.rs` стає випуском 2. Усе, що далі, замінює написане раніше. Спершу початок файлу й копія:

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

Чому б просто не скопіювати файл? Саме тоді хтось може писати, і копія вийде наполовину стара, наполовину нова. `VACUUM INTO` просить
копію в самої бази й отримує один узгоджений стан. Якщо цільовий файл уже є й у ньому щось записано, команда завершиться помилкою: жодна
копія не буде перезаписана випадково.

Копія, якої ніхто не відкривав, — це лише надія:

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

`PRAGMA integrity_check` змушує SQLite переглянути весь файл. А кількість показників каже, що це не справна, але *порожня* база.
`read_only` гарантує, що перевірка нічого не змінить.

### Крок 3: зміна, яка лише додає

Друга міграція, `migrations/0002_note.sql`:

```sql
ALTER TABLE readings ADD COLUMN note TEXT;
```

Випуск 1 пише рядки без нотатки. Їх і далі приймають, бо новий стовпець може бути порожнім. Таке правило для таблиць, з якими працюють
два випуски: **додавайте й нічого не забирайте**. Із `NOT NULL` стовпцю був би потрібен ще й `DEFAULT`.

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

### Крок 4: залиште шлях назад відкритим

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

`set_ignore_missing(true)` каже: якщо база бачила міграції, яких я не знаю, однаково працюй далі. Це правильно, лише доки всі міграції
тільки додають.

Але погляньте, кому потрібен цей рядок: *старому* випуску. Він має там бути ще до появи нового. Тож додайте ці три рядки й до випуску 1. У
вашому пакеті це означає: поверніться до `main.rs` із кроку 1, на хвилину заберіть `0002_note.sql` із теки, змініть `open`, зберіть і
знову скопіюйте програму в `old-store`. Потім поверніть код випуску 2 у `src/main.rs`, а `0002_note.sql` —
у теку.

### Крок 5: команди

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

### Крок 6: прорепетируйте випуск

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

Старий випуск працює з новою таблицею, і нічого не втрачено. Це і є ваш шлях назад: **стара програма й база така, як є**. Резервна копія
— для іншого випадку, коли зіпсовано самі дані.

[Який шлях назад?](pictures.yaml#way-back)

> Ви переїжджаєте. Ключі від старої квартири лишаєте в себе, доки не мине перша ніч у новій, а шафи фотографуєте, перш ніж хтось почне
> пакувати. Де порівняння не працює: речі можна перенести назад. А того, що записали після копії, з фотографії не дістанеш.

## 4. Зламайте

**Заберіть щось.** Ви вирішуєте, що `value` — невдала назва, і пишете `migrations/0003_units.sql`:

```sql
ALTER TABLE readings RENAME COLUMN value TO units;
```

Спершу зробіть копію, `target/debug/store my.db backup before3.db`, а тоді `cargo build`. Тепер запустіть обидва:

```text
$ target/debug/store my.db list
error: error returned from database: (code: 1) no such column: value
$ ./old-store my.db 2026-03-01 1437
Error: Database(SqliteError { code: 1, message: "table readings has no column named value" })
```

Новий випуск ви могли б полагодити. Старий уже в людей, його не полагодиш. Один рядок закрив шлях назад. Тепер допоможе лише копія.
Видаліть `0003_units.sql`, покладіть `before3.db` на місце `my.db` і зберіть знову.

А якщо стовпцю справді потрібна нова назва? Тоді за кілька випусків: додати новий стовпець, писати в обидва, читати з нового, а старий
прибрати, коли жоден старий випуск уже не працює.

**Зіпсуйте копію.** Запишіть кілька слів у файл `bad.db` і перевірте його:

```text
error: error returned from database: (code: 26) file is not a database
```

## Хто змінює таблиці

Кожна програма тут викликає `migrate`, коли відкриває базу даних. Для однієї копії на одній машині це нормально. Для
кількох копій, що стартують разом, — ні: кожна бачить, що кроку 2 бракує, і кожна намагається його зробити. Одна з них
зазнає невдачі й не стартує. Для PostgreSQL і MySQL `sqlx` бере від цього блокування, для SQLite — ні. До того ж довга
міграція затримує кожен старт, а невдала виглядає як зламана програма.

Тому в сервісі зміна таблиць — це **крок випуску**: одна команда, яку запускають один раз, після копії й перед новими
копіями програми. Програма під час старту лише дивиться й зупиняється зі зрозумілим повідомленням, коли таблиці застарі:

```rust
/// Міграції, які потрібні цій програмі, а база даних їх не бачила. Нічого не змінює.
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

Команди `migrate` і `start` — у [`code/examples/migrate.rs`](code/examples/migrate.rs):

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

Потім видаліть `tables.db`.

## Короткі правила

- Порядок випуску: тести, копія, перевірка копії, міграція, запуск, спостереження, а за першої поганої ознаки — назад.
- **Що таке погана ознака, вирішіть до випуску.** Після нього всі лише сподіваються.
- Міграція додає. Забирають в одному з наступних випусків.
- Шлях назад — це стара програма. Копія — для зіпсованих даних, і коштує вона всього, що записали після неї.
- Копія чогось варта, лише коли ви її відкривали. Одну тримайте й на іншій машині.

## 5. Ваша черга

П'ять задач у [`code/src/lib.rs`](code/src/lib.rs): чи переживе старий випуск міграцію, чи був тут новіший випуск, які копії можна
видалити, чи час повертатися назад і чого бракує в копії.

```bash
cargo test -p release -- --ignored
```

Потім додайте команду `backup` до власного сервісу й так само прорепетируйте його наступний випуск. Застрягли? Є
[підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- Перейменування крок за кроком зветься *expand and contract* («розширити й звузити») або *parallel change*.
- Якщо сервіс у контейнері, старий випуск — це старий образ. Збережіть його й запишіть його відбиток.
- Кілька серверів на одній базі оновлюють по черзі. Тоді два випуски працюють водночас, навіть коли все гаразд, і правило «лише додавати»
  потрібне вже не тільки на випадок біди.
