# Екосистема: що вже зробили інші

> **Спочатку потрібно:** [Ідіоми та безпека типів](../idioms/uk.md).

Комусь потрібні ваші показники в електронній таблиці, комусь у JSON, а хтось третій питає, скільки витрачено *за день*. Усе це
можна написати самому: аргументи, довідку, JSON, календар із високосними роками. Але інші це вже зробили, і краще, ніж вийде за
один вечір.

**Коротко:** *крейт* — це бібліотека, про яку хтось дбає. Ви описуєте типами, чого хочете, а роботу робить крейт. Та відтепер його код —
частина вашої програми, тож вибирайте уважно.

**Нове тут:** як вибрати крейт, `clap` для командного рядка, `jiff` для календаря, `serde_json`, необов'язкові можливості крейта.

## 1. Запустіть

```bash
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --from 2026-03-15 --format json
cargo run -p ecosystem -- --help
```

Перша команда закінчується такими рядками (наприкінці березня лічильник замінили, тож скільки тоді витрачено, не знає ніхто):

```text
15 Mar, 14 days: 2.6 a day
29 Mar, 14 days: unknown
12 Apr, 14 days: 2.4 a day
```

Прочитайте й довідку. Її ніхто не писав руками.

## 2. Передбачте

Що програма відповість на кожну з цих команд? І вгадайте, хто помітить помилку: ваш код чи якийсь крейт?

```bash
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --form json
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --from 2026-02-30
cargo run -p ecosystem -- no-such-file.txt
```

<details>
<summary>Відповіді</summary>

```text
error: unexpected argument '--form' found

  tip: a similar argument exists: '--from'
```

```text
error: invalid value '2026-02-30' for '--from <FROM>': parsed date is not valid: parameter 'day' for `2026-02` is invalid, must be in range `1..=28`
```

```text
error: cannot read the file: No such file or directory (os error 2)
```

Перше — робота `clap`. У другому два крейти працюють разом: `clap` просить `jiff` прочитати день. І лише третє повідомлення ваше.

</details>

## 3. Зберіть

### Крок 1: виберіть крейт

Шукайте на [crates.io](https://crates.io), а перш ніж щось додати, гляньте на п'ять речей:

1. Чи він вам потрібен? Двадцять власних рядків часто кращі за чужу бібліотеку.
2. Коли був останній випуск і чи відповідає хтось на запитання?
3. Хто ним користується?
4. Чи добрі його сторінки на [docs.rs](https://docs.rs)?
5. Що він тягне за собою і чи можна вам його брати (ліцензія)?

П'яте легко недооцінити. Це показує `cargo tree`: `serde_json` — це 5 крейтів разом із ним самим, `clap` із `derive` — 17. Усі вони
компілюються, і всі працюють із правами вашої програми.

У вашому `meterbook`:

```bash
cargo add clap@4.6.10 --features derive
cargo add jiff@1.1.1 --features serde
cargo add serde@1.0.230 --features derive
cargo add serde_json@1.0.157
```

`jiff` у вас уже є, тепер він отримує ще одну *можливість* (feature). Це частина крейта, яка компілюється, лише коли хтось про неї
попросить.

### Крок 2: командний рядок як тип

Експорт стає окремою програмою поруч із першою: файл `src/bin/export.rs`. Тепер у пакеті дві програми, тож скажіть Cargo, котру з них
означає `cargo run`. У `Cargo.toml`, під `[package]`:

```toml
default-run = "meterbook"
```

`export.rs` починається з того, що може набрати користувач:

```rust
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use meterbook::{Kind, Reading, describe, load};
use jiff::civil::Date;
use serde::Serialize;

/// Export the readings of a meter, one entry for each period between two readings.
#[derive(Debug, Parser)]
struct Cli {
    /// The file with the readings
    file: PathBuf,
    /// Leave out periods that begin before this day, for example 2026-03-01
    #[arg(long)]
    from: Option<Date>,
    /// How to write the result
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
}

#[derive(Debug, Clone, Copy, PartialEq, ValueEnum)]
enum Format {
    /// Lines for people
    Text,
    /// For other programs
    Json,
    /// For a spreadsheet
    Csv,
}
```

- **Вирішують типи.** `PathBuf` треба вказати, `Option<Date>` можна пропустити. `Date` приймає лише дні, які справді є. Enum із
  `ValueEnum` приймає лише власні назви.
- `#[arg(long)]` робить із поля `from` параметр `--from`. Без нього поле впізнають за місцем, як-от `file`.
- **Коментарі з `///` стають довідкою.** Тепер їх читають і користувачі.

Усе це ви вже писали вручну, і було корисно побачити, як воно влаштоване. Але на третьому параметрі це перестає тішити.

### Крок 3: порахуйте дні

Бібліотека має впустити нову програму: у `lib.rs` зробіть публічними (`pub`) `Kind`, `Reading` з усіма трьома полями й `load`.

```rust
/// What was used between two readings.
#[derive(Debug, PartialEq, Serialize)]
struct Period {
    from: Date,
    to: Date,
    days: i32,
    /// `None` when the meter was changed or went down: then nobody knows.
    #[serde(skip_serializing_if = "Option::is_none")]
    units: Option<u32>,
}

impl Period {
    fn between(previous: &Reading, next: &Reading) -> Result<Period, jiff::Error> {
        let from: Date = previous.day.to_string().parse()?;
        let to: Date = next.day.to_string().parse()?;
        let units = match next.kind {
            Kind::NewMeter => None,
            Kind::Ordinary => next.value.checked_sub(previous.value),
        };
        Ok(Period {
            from,
            to,
            days: from.until(to)?.get_days(),
            units,
        })
    }

    /// The average, if there is one: not for a new meter, and not for two readings of one day.
    fn per_day(&self) -> Option<f64> {
        self.units
            .filter(|_| self.days > 0)
            .map(|units| f64::from(units) / f64::from(self.days))
    }
}
```

Скільки днів між 15 лютого й 1 березня? 14, а у високосному році 15. `until` це знає. Календар здається простим, але таким не є:
ніколи не рахуйте, ніби «у місяці 30 днів».

`Date` — це день у календарі, часового поясу в нього немає. Якщо потрібна мить («коли прийшов запит?»), беріть `jiff::Timestamp`,
зберігайте його, а часовий пояс вибирайте, лише коли показуєте.

```rust
fn periods(readings: &[Reading], from: Option<Date>) -> Result<Vec<Period>, jiff::Error> {
    let mut periods = readings
        .windows(2)
        .map(|pair| Period::between(&pair[0], &pair[1]))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(first) = from {
        periods.retain(|period| period.from >= first);
    }
    Ok(periods)
}
```

`from` можна порівнювати через `>=`, бо `jiff` реалізував `PartialOrd` для `Date`. `retain` лишає ті елементи, для яких замикання каже
`true`.

### Крок 4: три форми

```rust
fn write_text(periods: &[Period]) -> String {
    periods
        .iter()
        .map(|period| {
            let from = period.from.strftime("%d %b");
            let days = period.days;
            match period.per_day() {
                Some(units) => format!("{from}, {days} days: {units:.1} a day\n"),
                None => format!("{from}, {days} days: unknown\n"),
            }
        })
        .collect()
}

fn write_csv(periods: &[Period]) -> String {
    let mut lines = vec!["from,to,days,units".to_string()];
    for period in periods {
        let units = period
            .units
            .map_or(String::new(), |units| units.to_string());
        lines.push(format!(
            "{},{},{},{units}",
            period.from, period.to, period.days
        ));
    }
    lines.join("\n") + "\n"
}
```

Для JSON писати майже нічого. `#[derive(Serialize)]` із `serde` розповідає, з чого складається `Period`, а `serde_json` робить із цього
текст. Навіть дати записуються самі, завдяки можливості
`serde` крейта `jiff`. `skip_serializing_if` пропускає поле, у якому нічого немає.

CSV тут написано вручну, і це нормально, доки в ньому лише числа й дні. Щойно може трапитися текст із комою чи лапками, беріть
крейт `csv`.

```rust
fn run(cli: &Cli) -> Result<String, String> {
    let readings = load(&cli.file.to_string_lossy()).map_err(|error| describe(&error))?;
    let periods = periods(&readings, cli.from).map_err(|error| error.to_string())?;
    match cli.format {
        Format::Text => Ok(write_text(&periods)),
        Format::Csv => Ok(write_csv(&periods)),
        Format::Json => serde_json::to_string_pretty(&periods)
            .map(|json| json + "\n")
            .map_err(|error| error.to_string()),
    }
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
```

`Cli::parse()` читає аргументи. Якщо вони хибні або хтось просить `--help`, він сам друкує текст і завершує програму. У тесті
`Cli::try_parse_from([...])` дає натомість `Result`.

```bash
cargo run --bin export -- readings.txt --format csv
```

> Тостер на кухню ви не майструєте, а купуєте: дивитеся, хто його зробив, читаєте інструкцію, міряєте полицю. Де порівняння не
> працює: тостер, яким не користуються, просто стоїть. А кожен крейт у програмі компілюється, працює з усіма вашими правами, і
> його треба оновлювати.

## 4. Зламайте

**Заберіть можливість.** У `Cargo.toml` приберіть `serde` з можливостей `jiff`:

```text
error[E0277]: the trait bound `jiff::civil::Date: serde::Serialize` is not satisfied
  = note: for types from other crates check whether the crate offers a `serde` feature flag
```

Цю помилку ви бачитимете часто, і вона не означає, що ваш код хибний. Компілятор навіть підказує, що шукати.

**Попросіть короткі назви.** Напишіть `#[arg(short, long)]` і для `from`, і для `format`. Усе компілюється, а потім:

```text
Command ecosystem: Short option names must be unique for each argument, but '-f' is in use by both 'from' and 'format'
```

Деякі помилки крейт знаходить лише тоді, коли програма працює. Тому є такий маленький тест, і він потрібен кожній програмі з
`clap` (разом із `use clap::CommandFactory;`):

```rust
#[test]
fn the_command_line_is_well_formed() {
    Cli::command().debug_assert();
}
```

## Короткі правила

- Спершу спитайте, чи потрібен вам крейт, а тоді, чи про нього дбають.
- Вмикайте лише ті можливості, якими користуєтеся. Що прийшло разом із ними, покаже `cargo tree`.
- Додавайте `Cargo.lock` у git, щоб кожна машина збирала ті самі версії.
- Ніколи не пишіть самі календар, читання JSON чи криптографію.
- Щоб виміряти, скільки щось триває, беріть `std::time::Instant`: він ніколи не йде назад. Звичайний годинник можуть перевести.
- У `HashMap` немає порядку. Де порядок важливий, беріть `BTreeMap` або сортуйте.
- Дані ззовні одразу перетворюйте на власні типи. У налаштуваннях відхиляйте невідомі поля (`deny_unknown_fields`), щоб одруківка була
  помітна.

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): порахувати слова, прочитати тривалість на кшталт `1h30m`, дістати завдання з JSON,
порахувати дні й місяці різної довжини, скласти налаштування з шарів і навмання вибрати переможців. Для деяких доведеться зазирнути в
документацію крейта. Це частина задачі.

```bash
cargo test -p ecosystem -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- Назви з `!`, як-от `println!`, — це *макроси*: вони пишуть код ще до перевірки типів. Власний можна написати через `macro_rules!`.
  Робіть це, лише коли не впорається функція, наприклад коли аргументів може бути скільки завгодно.
- `rand::rng()` дає випадкові числа для ігор і розіграшів. Той самий `StdRng::seed_from_u64(7)` завжди дає той самий ряд: для тестів
  це добре, для таємниць непридатно.
- Для складних текстів є бібліотеки-парсери, наприклад `winnow`. Для кількох слів досить `split_whitespace` і `split_once`.
