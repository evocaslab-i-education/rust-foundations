# Тестирование

> **Сначала нужно:** Итераторы и замыкания.

Программа уже многое умеет: читает, проверяет, добавляет, сохраняет, считает деньги. Каждый раз, когда вы меняете что-то
одно, молча может сломаться другое. Проверять каждый раз все команды руками вы не станете. В этом блоке программа
получает тесты, которые это заметят.

**Коротко:** правила переезжают в **библиотеку**, которая ничего не печатает и не знает, который час. Маленькие тесты
проверяют по одному правилу изнутри, а несколько больших пользуются программой снаружи, с файлом и часами, которые
выбирает сам тест.

**Новое здесь:** библиотека и программа в одном пакете, `pub`, таблица случаев, тесты в `tests/`, подставные часы,
примеры в комментариях, которые запускаются как тесты.

## 1. Запустите

В папке курса:

```bash
mkdir -p target
cp blocks/testing/code/data/readings.txt target/tests.txt
cargo run -p testing -- target/tests.txt add today 60
```

Последний период заканчивается **сегодня**; у меня это было

```text
2026-04-26 .. 2026-12-26: used 19
```

У вас день будет другой. Как же тестировать программу, которая каждый день отвечает по-разному? Сначала её тесты:

```bash
cargo test -p testing
```

```text
running 13 tests
test meterbook::price::tests::money_always_has_two_digits_after_the_point ... ok
...
running 3 tests
test a_refused_reading_leaves_the_file_alone ... ok
test add_today_takes_the_day_from_the_clock ... ok
test the_program_reports_a_missing_file ... ok
```

Здесь несколько групп: тесты внутри библиотеки, тесты в папке `tests/` и примеры из комментариев. Шесть с пометкой
`ignored` — это ваши упражнения.

## 2. Предскажите

Откройте [`code/src/meterbook.rs`](code/src/meterbook.rs) и нарочно сломайте правило: в `highest` замените
`units > most` на `units >= most`. Программа по-прежнему собирается и для нашего файла печатает то же самое.

Упадёт ли какой-нибудь тест? Какой, судя по названию? Запишите и снова запустите `cargo test -p testing`.

<details>
<summary>Что произойдёт</summary>

Упадёт `the_first_of_equal_periods_is_the_highest`, и только он. С `>=` из двух равных периодов побеждает **последний**,
а в нашем файле двух одинаковых наибольших нет, поэтому руками вы бы этого не заметили.

</details>

Верните как было. Именно так узнают, стоит ли тест чего-нибудь: сломать правило и посмотреть, скажет ли он об этом.

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Готовая программа — это [`code/src/main.rs`](code/src/main.rs) с библиотекой
[`code/src/meterbook.rs`](code/src/meterbook.rs), а программа после шага 1 лежит в
[`code/examples`](code/examples/step1/main.rs).

### Шаг 1: возвращать строки, печатать в одном месте

Посмотреть на экран тест не может, а на значение может. Поэтому функции перестают печатать и возвращают строки:

```rust
fn report(readings: &[Reading]) -> Vec<String> {
    let mut lines: Vec<String> = readings
        .windows(2)
        .map(|pair| {
            let text = match use_between(&pair[0], &pair[1]) {
                Use::Units(units) => format!("used {units}"),
                Use::NewMeter => "new meter".to_string(),
                Use::WentDown => "the reading went down".to_string(),
            };
            format!("{} .. {}: {text}", pair[0].day, pair[1].day)
        })
        .collect();
    lines.push(match highest(readings) {
        Some((day, units)) => format!("highest: {units} units, up to {day}"),
        None => "nothing to compare yet".to_string(),
    });
    lines
}
```

`print_cost` получает новое имя, потому что больше не печатает:

```rust
fn cost_lines(readings: &[Reading], price: &dyn Price) -> Vec<String> {
    let mut lines = vec![price.label()];
    for (day, units) in uses(readings) {
        lines.push(format!("{day}: {}", price.line(units)));
    }
    lines.push(format!("total: {}", total(readings, price)));
    lines
}
```

Теперь сами сделайте то же с `show_cost` и `show_months`. Обе возвращают `Result<Vec<String>, AppError>`: начните с
пустого `lines`, каждый `println!(...)` превратите в `lines.push(format!(...))`, а закончите `Ok(lines)`.

`run` передаёт строки дальше. Измените её первую строку и конец:

```rust
fn run(args: &[String]) -> Result<Vec<String>, AppError> {
```

```rust
    Ok(report(&readings))
```

а печатает только `main`. Её первая ветка становится такой:

```rust
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
```

Один из старых тестов сравнивает весь результат `run(&[])`; теперь он берёт оттуда только ошибку:
`run(&[]).err().map(|error| exit_code(&error))` равно `Some(2)`. Каждая команда печатает то же, что и раньше.

### Шаг 2: библиотека и тонкая программа

В пакете может быть и то и другое: `src/lib.rs` — библиотека, `src/main.rs` — программа, которая ей пользуется.
Библиотека называется так же, как пакет.

1. Переименуйте `src/main.rs` в `src/lib.rs`. `price.rs` остаётся на месте.
2. Вырежьте из `lib.rs` функцию `main`, а вместе с ней строки `use` для `env` и `ExitCode`.
3. Создайте новый короткий `src/main.rs` с `main` и таким началом:

```rust
use std::env;
use std::process::ExitCode;

use meterbook::{describe, exit_code, run};
```

Соберите. Компилятор говорит, что `describe`, `exit_code` и `run` **приватные**: библиотека показывает только то, что
помечено `pub`. Напишите `pub` перед этими тремя функциями, перед `enum AppError` и `enum LineError` (это часть того,
что возвращает `run`) и перед `mod price;`. Остальное остаётся скрытым, и вы можете когда угодно это переименовать,
никому ничего не сломав.

### Шаг 3: таблица случаев

В `use_between` живёт главное правило программы, и случаев в нём четыре. В четырёх копиях теста не было бы видно, чем
они различаются, поэтому сложите случаи в список. В `mod tests` файла `lib.rs`:

```rust
    #[test]
    fn a_difference_has_one_of_three_meanings() -> Result<(), AppError> {
        let cases = [
            ("a 10\nb 15\n", Use::Units(5)),
            ("a 10\nb 10\n", Use::Units(0)),
            ("a 10\nb 9\n", Use::WentDown),
            ("a 10\nb 3 new\n", Use::NewMeter),
        ];
        for (text, expected) in cases {
            let readings = parse_text(text)?;
            assert_eq!(
                use_between(&readings[0], &readings[1]),
                expected,
                "text {text:?}"
            );
        }
        Ok(())
    }
```

- Текст в конце `assert_eq!` печатается, когда случай не прошёл. Без него вы бы не знали, **какая** это была строка.
- Тест может возвращать `Result`, поэтому в нём работает `?`. `Err` проваливает тест.
- Название говорит о правиле, а не о функции. Когда тест падает, уже по названию видно, что сломано.
- То, что нужно тесту, допишите в строку `use super::{...}` выше.

Посмотрите на границы: здесь есть и 0 единиц, и на одну меньше. Большинство ошибок живёт именно на таких границах.

### Шаг 4: часы приходят снаружи

Мы хотим `add today 60`. Но тесту, который спрашивает настоящие часы, каждый день был бы нужен новый ответ. Поэтому
библиотека спрашивает не компьютер, а **того, кого ей дали**. В `lib.rs`:

```rust
/// Where the day comes from.
pub trait Clock {
    /// Today, written as `2026-03-31`.
    fn today(&self) -> String;
}

/// Add the reading that `words` describe and save the file. The word `today` stands for the day.
fn add_and_save(
    path: &str,
    readings: &mut Vec<Reading>,
    words: &[String],
    clock: &dyn Clock,
) -> Result<(), AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}
```

`run` получает такой же второй параметр, `clock: &dyn Clock`, и передаёт его дальше: `&args[2..], clock`. Уберите строку
с `run(&[])` из `a_missing_file_has_exit_code_1` в `lib.rs` (и `run` из `use super::{...}`): на шаге 5 `run` будут
проверять тесты снаружи, с подставными часами.

Настоящие часы принадлежат программе. Стандартная библиотека не знает календарных дней, поэтому возьмите крейт:

```bash
cargo add jiff@1.1.1
```

В `main.rs` добавьте `Clock` к именам из `meterbook`, а затем:

```rust
/// The clock of this computer.
struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> String {
        jiff::ZonedDateTime::now().date().to_string()
    }
}
```

`main` вызывает `run(&args, &SystemClock)`. Попробуйте со своим файлом: `cargo run -- readings.txt add today 60`.

### Шаг 5: вся программа снаружи

Создайте рядом с `src` папку `tests`, а в ней файл `program.rs`. Каждый файл там — отдельная программа, которая
пользуется вашей библиотекой как посторонняя: видит только то, что `pub`.

```rust
use std::fs;
use std::process::Command;

use meterbook::{Clock, exit_code, run};
```

```rust
/// A clock that always shows the same day.
struct FixedClock;

impl Clock for FixedClock {
    fn today(&self) -> String {
        "2026-05-01".to_string()
    }
}

/// Write a file for one test and return its path. Tests run at the same time: give each its own name.
fn new_file(name: &str, text: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, text).expect("the test can write its file");
    path
}

/// The arguments as `run` wants them.
fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn add_today_takes_the_day_from_the_clock() {
    let path = new_file("today.txt", "2026-04-26 100\n");
    let lines = run(&args(&[&path, "add", "today", "140"]), &FixedClock).unwrap_or_default();
    assert_eq!(
        lines,
        [
            "2026-04-26 .. 2026-05-01: used 40",
            "highest: 40 units, up to 2026-05-01"
        ]
    );
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n2026-05-01 140\n");
}
```

- `FixedClock` — **подставной** объект (fake): он заменяет настоящий и всегда отвечает одинаково. Для теста навсегда
  первое мая.
- `CARGO_TARGET_TMPDIR` — папка, которую Cargo создаёт для таких тестов. `env!` вставляет её путь в программу во время
  сборки.
- `expect` останавливает тест с вашим сообщением, когда что-то не удалось. В тесте это правильно: без файла ему нечего
  проверять. В самой программе вы бы вернули ошибку.

Следующий тест важнее, чем кажется, потому что проверяет то, чего случиться **не** должно:

```rust
#[test]
fn a_refused_reading_leaves_the_file_alone() {
    let path = new_file("refused.txt", "2026-04-26 100\n");
    let error = run(&args(&[&path, "add", "today", "90"]), &FixedClock).err();
    assert_eq!(error.map(|error| exit_code(&error)), Some(2));
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n");
}
```

А ещё один тест запускает готовую программу, как это сделал бы терминал. Только он видит код выхода и то, куда идёт
текст:

```rust
#[test]
fn the_program_reports_a_missing_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_meterbook"))
        .arg("no-such-file.txt")
        .output()
        .expect("the program starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty(), "errors do not go to stdout");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.starts_with("error: cannot read the file"), "{said}");
}
```

`CARGO_BIN_EXE_meterbook` — это путь к вашей собранной программе; последнее слово — её имя. Теперь запустите
`cargo test`.

> На авиатренажёре инструктор сам задаёт грозу и час, и пилот десять раз отрабатывает одну и ту же посадку. Непогоды
> никто не ждёт. `FixedClock` — такая гроза на заказ. Где сравнение не работает: тренажёр делают как можно более похожим
> на настоящий самолёт, а подставной объект — как можно более простым. О настоящих часах он ничего не говорит: их вы
> пробуете сами, один раз.

## 4. Сломайте

В `tests/program.rs` попробуйте добраться до функции, которая не `pub`:

```rust
use meterbook::use_between;
```

```text
error[E0603]: function `use_between` is private
```

Это не препятствие, а знак. Либо правило можно проверить через `run`, либо его тесту место внутри библиотеки, в
`mod tests`, где `use super::...` видит и приватное. Не пишите `pub` только ради теста. Уберите эту строку.

## Короткие правила

- Много маленьких тестов правил в `mod tests`, несколько тестов всей программы в `tests/`. Маленькие быстрые и точно
  говорят, что сломалось; большие показывают, что части подходят друг к другу.
- Проверяйте, что программа обещает, а не как она это делает. Тогда внутренности можно переписать, а тесты останутся.
- Нашли ошибку? Сначала напишите тест, который из-за неё падает, а потом исправьте. Незаметно она уже не вернётся.
- То, что каждый раз отвечает по-разному (часы, сеть, случайность), приходит снаружи: значением, если хватает одного,
  или трейтом, если код сам решает, спрашивать ли и когда.
- Тесты выполняются **одновременно**. Два теста, которые пишут в один файл, падают время от времени, а это хуже, чем
  всегда.

Пригодится: `cargo test today` запускает только тесты, в названии которых есть `today`. `cargo test -- --nocapture`
показывает ещё и то, что печатают успешные тесты.

> **По желанию: примеры, которые не устаревают.** Блок кода в `///`-комментарии библиотеки — тоже тест, его называют
> **doc test**. Один такой есть над `Money` в [`price.rs`](code/src/meterbook/price.rs). Если `Money` изменится, а
> пример нет, `cargo test` упадёт.

## 5. Ваша очередь

Шесть функций в [`code/src/lib.rs`](code/src/lib.rs): о текстах, магазине и страницах. На этот раз сначала прочитайте их
тесты в [`code/tests/exercises.rs`](code/tests/exercises.rs): там есть таблицы, неизменные часы и подставной объект,
который записывает, что ему сказали. В упражнении 5 один тест проверяет не пример, а **правило** на 500 выдуманных
текстах.

```bash
cargo test -p testing -- --ignored
```

Потом наоборот: возьмите одно решённое упражнение, немного сломайте его и посмотрите, заметит ли это тест.

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

По желанию: «Инструменты» (возможности пакета, рабочие пространства, проверка зависимостей и библиотеки, которые сами
придумывают случаи для тестов). Откройте, когда у вашей программы появятся первые зависимости побольше.
