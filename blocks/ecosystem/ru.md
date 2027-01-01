# Экосистема: что уже сделали другие

> **Сначала нужно:** Идиомы и безопасность типов.

Кому-то нужны ваши показания в электронной таблице, кому-то в JSON, а кто-то третий спрашивает, сколько израсходовано
*за день*. Всё это можно написать самому: аргументы, справку, JSON, календарь с високосными годами. Но другие это уже
сделали, и лучше, чем получится за один вечер.

**Коротко:** *крейт* — это библиотека, о которой кто-то заботится. Вы описываете типами, чего хотите, а работу делает
крейт. Но с этого момента его код — часть вашей программы, поэтому выбирайте внимательно.

**Новое здесь:** как выбрать крейт, `clap` для командной строки, `jiff` для календаря, `serde_json`, необязательные
возможности крейта.

## 1. Запустите

```bash
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --from 2026-03-15 --format json
cargo run -p ecosystem -- --help
```

Первая команда заканчивается такими строками (в конце марта счётчик заменили, поэтому сколько тогда израсходовано, не
знает никто):

```text
15 Mar, 14 days: 2.6 a day
29 Mar, 14 days: unknown
12 Apr, 14 days: 2.4 a day
```

Прочитайте и справку. Её никто не писал руками.

## 2. Предскажите

Что программа ответит на каждую из этих команд? И угадайте, кто заметит ошибку: ваш код или какой-то крейт?

```bash
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --form json
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --from 2026-02-30
cargo run -p ecosystem -- no-such-file.txt
```

<details>
<summary>Ответы</summary>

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

Первое — работа `clap`. Во втором два крейта работают вместе: `clap` просит `jiff` прочитать день. И только третье
сообщение ваше.

</details>

## 3. Соберите

### Шаг 1: выберите крейт

Ищите на [crates.io](https://crates.io), а прежде чем что-то добавить, посмотрите на пять вещей:

1. Нужен ли он вам? Двадцать собственных строк часто лучше чужой библиотеки.
2. Когда был последний выпуск и отвечает ли кто-нибудь на вопросы?
3. Кто им пользуется?
4. Хороши ли его страницы на [docs.rs](https://docs.rs)?
5. Что он тянет за собой и можно ли вам его брать (лицензия)?

Пятое легко недооценить. Это показывает `cargo tree`: `serde_json` — это 5 крейтов вместе с ним самим, а `clap` с
`derive` — это 17 крейтов. Все они компилируются, и все работают с правами вашей программы.

В вашем `meterbook`:

```bash
cargo add clap@4.6.10 --features derive
cargo add jiff@1.1.1 --features serde
cargo add serde@1.0.230 --features derive
cargo add serde_json@1.0.157
```

`jiff` у вас уже есть, теперь он получает ещё одну *возможность* (feature). Это часть крейта, которая компилируется,
только если кто-то о ней попросит.

### Шаг 2: командная строка как тип

Экспорт становится отдельной программой рядом с первой: файл `src/bin/export.rs`. Теперь в пакете две программы, поэтому
скажите Cargo, какую из них означает `cargo run`. В `Cargo.toml`, под `[package]`:

```toml
default-run = "meterbook"
```

`export.rs` начинается с того, что может набрать пользователь:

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

- **Решают типы.** `PathBuf` нужно указать, `Option<Date>` можно пропустить. `Date` принимает только дни, которые
  действительно есть. Enum с `ValueEnum` принимает только собственные имена.
- `#[arg(long)]` делает из поля `from` параметр `--from`. Без него поле узнают по месту, как `file`.
- **Комментарии с `///` становятся справкой.** Теперь их читают и пользователи.

Всё это вы уже писали вручную, и было полезно увидеть, как оно устроено. Но на третьем параметре это перестаёт радовать.

### Шаг 3: посчитайте дни

Библиотека должна впустить новую программу: в `lib.rs` сделайте публичными (`pub`) `Kind`, `Reading` со всеми тремя
полями и `load`.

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

Сколько дней между 15 февраля и 1 марта? 14, а в високосном году 15. `until` это знает. Календарь кажется простым, но
это не так: никогда не считайте, будто «в месяце 30 дней».

`Date` — это день в календаре, часового пояса у него нет. Если нужен момент («когда пришёл запрос?»), берите
`jiff::Timestamp`, храните его, а часовой пояс выбирайте, только когда показываете.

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

`from` можно сравнивать через `>=`, потому что `jiff` реализовал `PartialOrd` для `Date`. `retain` оставляет те
элементы, для которых замыкание говорит `true`.

### Шаг 4: три формы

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

Для JSON писать почти нечего. `#[derive(Serialize)]` из `serde` рассказывает, из чего состоит `Period`, а `serde_json`
делает из этого текст. Даже даты записываются сами, благодаря возможности `serde` крейта `jiff`. `skip_serializing_if`
пропускает поле, в котором ничего нет.

CSV здесь написан вручную, и это нормально, пока в нём только числа и дни. Как только может встретиться текст с запятой
или кавычками, берите крейт `csv`.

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

`Cli::parse()` читает аргументы. Если они неверны или кто-то просит `--help`, он сам печатает текст и завершает
программу. В тесте `Cli::try_parse_from([...])` вместо этого даёт `Result`.

```bash
cargo run --bin export -- readings.txt --format csv
```

> Тостер на кухню вы не мастерите, а покупаете: смотрите, кто его сделал, читаете инструкцию, измеряете полку. Где
> сравнение не работает: тостер, которым не пользуются, просто стоит. А каждый крейт в программе компилируется, работает
> со всеми вашими правами, и его нужно обновлять.

## 4. Сломайте

**Уберите возможность.** В `Cargo.toml` удалите `serde` из возможностей `jiff`:

```text
error[E0277]: the trait bound `jiff::civil::Date: serde::Serialize` is not satisfied
  = note: for types from other crates check whether the crate offers a `serde` feature flag
```

Эту ошибку вы будете видеть часто, и она не означает, что ваш код неверен. Компилятор даже подсказывает, что искать.

**Попросите короткие имена.** Напишите `#[arg(short, long)]` и для `from`, и для `format`. Всё компилируется, а потом:

```text
Command ecosystem: Short option names must be unique for each argument, but '-f' is in use by both 'from' and 'format'
```

Некоторые ошибки крейт находит, только когда программа работает. Поэтому есть такой маленький тест, и он нужен каждой
программе с `clap` (вместе с `use clap::CommandFactory;`):

```rust
#[test]
fn the_command_line_is_well_formed() {
    Cli::command().debug_assert();
}
```

## Короткие правила

- Сначала спросите, нужен ли вам крейт, а затем, заботятся ли о нём.
- Включайте только те возможности, которыми пользуетесь. Что пришло вместе с ними, покажет `cargo tree`.
- Добавляйте `Cargo.lock` в git, чтобы каждая машина собирала одни и те же версии.
- Никогда не пишите сами календарь, чтение JSON или криптографию.
- Чтобы измерить, сколько что-то длится, берите `std::time::Instant`: он никогда не идёт назад. Обычные часы могут
  перевести.
- У `HashMap` нет порядка. Где порядок важен, берите `BTreeMap` или сортируйте.
- Данные снаружи сразу превращайте в собственные типы. В настройках отклоняйте неизвестные поля (`deny_unknown_fields`),
  чтобы опечатка была заметна.

## 5. Ваша очередь

Семь задач в [`code/src/lib.rs`](code/src/lib.rs): посчитать слова, прочитать длительность вроде `1h30m`, достать задачи
из JSON, посчитать дни и месяцы разной длины, собрать настройки из слоёв и наугад выбрать победителей. Для некоторых
придётся заглянуть в документацию крейта. Это часть задачи.

```bash
cargo test -p ecosystem -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- Имена с `!`, такие как `println!`, — это *макросы*: они пишут код ещё до проверки типов. Собственный можно написать
  через `macro_rules!`. Делайте это, только когда не справится функция, например когда аргументов может быть сколько
  угодно.
- `rand::rng()` даёт случайные числа для игр и розыгрышей. Один и тот же `StdRng::seed_from_u64(7)` всегда даёт один и
  тот же ряд: для тестов это хорошо, для секретов непригодно.
- Для сложных текстов есть библиотеки-парсеры, например `winnow`. Для нескольких слов достаточно `split_whitespace` и
  `split_once`.
