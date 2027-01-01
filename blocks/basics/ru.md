# Основы

> **Сначала нужно:** Введение.

В прошлый раз программа брала два показания из командной строки. Теперь показаний много, они лежат в файле, а программа
делает из них отчёт: сколько израсходовано за каждый период и когда израсходовано больше всего.

**Новое здесь:** `struct`, `enum`, `Vec`, цикл, `Option` в собственной функции и текст.

## 1. Запустите

В папке курса:

```bash
cargo run -p basics -- blocks/basics/code/data/readings.txt
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
highest: 150 units, up to 2026-03-31
```

Откройте [`code/data/readings.txt`](code/data/readings.txt): в каждой строке день и показание, а слово `new` означает,
что счётчик заменили и новый начал с этого числа.

## 2. Предскажите

Откройте два других файла, запишите, что напечатает программа, и только потом запускайте.

```bash
cargo run -p basics -- blocks/basics/code/data/went-down.txt
cargo run -p basics -- blocks/basics/code/data/one-reading.txt
```

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Полная программа каждого шага лежит в [`code/examples`](code/examples)
(последнего шага — в [`code/src/main.rs`](code/src/main.rs)).

### Шаг 1: у показания есть день и значение

Замените всё содержимое `src/main.rs`:

```rust
struct Reading {
    day: String,
    value: u32,
}

fn main() {
    let first = Reading {
        day: String::from("2026-01-31"),
        value: 1200,
    };
    println!("{}: {}", first.day, first.value);
}
```

```text
2026-01-31: 1200
```

- `struct` объединяет несколько значений под одним именем и даёт каждому своё имя, **поле**. К полю обращаются через
  точку: `first.day`.
- `String` — текст, которым программа владеет. `"2026-01-31"` в кавычках — неизменный кусок текста, вшитый в программу;
  `String::from` делает из него собственную копию.
- Переменные не меняются, пока вы не напишете `let mut`. Повторный `let` с тем же именем создаёт новую переменную, даже
  другого типа (это называется затенением, shadowing).
- Числовых типов несколько: `u32` без знака, `i32` и `i64` со знаком (бывают отрицательными), `f64` для дробных.
- В Rust нет `null`. Когда значения может не быть, об этом говорит тип: `Option`, как в предыдущем блоке.

### Шаг 2: список и сравнение соседей

Добавьте функции и замените `main`:

```rust
fn report(readings: &[Reading]) {
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        match next.value.checked_sub(previous.value) {
            Some(units) => println!("{} .. {}: used {units}", previous.day, next.day),
            None => println!("{} .. {}: the reading went down", previous.day, next.day),
        }
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Some(units) = pair[1].value.checked_sub(pair[0].value) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.clone(), units));
            }
        }
    }
    best
}

fn reading(day: &str, value: u32) -> Reading {
    Reading {
        day: day.to_string(),
        value,
    }
}

fn main() {
    let readings = vec![
        reading("2026-01-31", 1200),
        reading("2026-02-28", 1340),
        reading("2026-03-31", 1490),
    ];
    report(&readings);
}
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
highest: 150 units, up to 2026-03-31
```

- `vec![...]` создаёт `Vec`, список, который может расти. Все его элементы одного типа. У массива `[u32; 3]`, в отличие
  от него, длина постоянная.
- `&[Reading]` читайте так: «посмотреть на список показаний, не забирая его». Поэтому в `main` написано
  `report(&readings)`. Такой взгляд на весь список или на его часть называется **срезом** (slice). Почему это важно,
  показывает следующий блок.
- `windows(2)` даёт по очереди каждую пару соседей: (0, 1), потом (1, 2). `for` проходит по ним. `pair[0]` — первый в
  паре: счёт начинается с нуля.
- `if let Some(units) = ...` выполняет свой блок, только когда значение есть. Это более короткий `match` с одной важной
  веткой.
- `(String, u32)` — это **кортеж** (tuple): два значения разных типов вместе. `Option<(String, u32)>` означает «может
  быть, самый большой период есть, а может быть, сравнивать ещё нечего». `match best` с `(_, most)` берёт второе
  значение кортежа.
- `best` сначала пуст, а потом помнит самый большой период из пройденных. Поэтому нужен `let mut`.
- `.clone()` делает копию текста, чтобы у `best` был свой. Это стоит памяти и времени; в следующем блоке вы уберёте эту
  копию. А пока **клонируйте спокойно**.
- Последнее выражение функции без `;` — это её результат: `best` в `highest`. `if` и `match` тоже выражения, поэтому их
  значение можно положить в переменную, как `is_higher`.

> **Ошибка E0382, которая может вам встретиться.** Если отдать функции сам список, а не `&список`, он **переместится** в
> функцию, и старым именем пользоваться уже нельзя:
>
> ```rust
> fn count(readings: Vec<Reading>) -> usize {
>     readings.len()
> }
> ```
>
> ```text
> error[E0382]: borrow of moved value: `readings`
> ```
>
> (`usize` — тип для длин и номеров в списке: целое число без знака.)
>
> Чтобы исправить, принимайте `&[Reading]` и передавайте `&readings`. Почему Rust так делает, объясняет блок «Владение и
> память», сразу после этого.

### Шаг 3: прочитать файл

Вместо трёх показаний, вписанных в код, читаем файл. Функцию `reading` уберите.

```rust
use std::env;
use std::fs;
```

```rust
fn parse_line(line: &str) -> Option<Reading> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }
    match parts[1].parse::<u32>() {
        Ok(value) => Some(Reading {
            day: parts[0].to_string(),
            value,
        }),
        Err(_) => None,
    }
}

fn parse_text(text: &str) -> Vec<Reading> {
    let mut readings = Vec::new();
    for line in text.lines() {
        match parse_line(line) {
            Some(reading) => readings.push(reading),
            None => eprintln!("skipped: {line}"),
        }
    }
    readings
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("give the file with the readings");
        return;
    }
    match fs::read_to_string(&args[0]) {
        Ok(text) => report(&parse_text(&text)),
        Err(error) => eprintln!("cannot read {}: {error}", args[0]),
    }
}
```

Скопируйте [`code/data/readings.txt`](code/data/readings.txt) в свою папку `meterbook` и запустите:

```bash
cargo run -- readings.txt
```

```text
skipped: 2026-04-15 5 new
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-30: the reading went down
highest: 150 units, up to 2026-03-31
```

Две странности: строка с `new` пропущена, а дальше отчёт ошибочно говорит, что показание уменьшилось. Шаг 4 это
исправит.

- `&str` — заимствованный текст: взгляд на чью-то строку. `String` владеет своим текстом и может расти. Оба хранят
  UTF-8, поэтому `len()` считает **байты**, а не буквы: `"Привіт".len()` равно 12, а `"Привіт".chars().count()` равно 6.
- `split_whitespace()` делит строку по пробелам, `lines()` делит текст на строки.
- `Vec::new()` и `push` строят список по одному элементу.
- `fs::read_to_string` читает весь файл. Как и у `parse`, у неё может не получиться, поэтому она возвращает `Result`.
- `collect()` и `to_string()` здесь ещё **рецепт**: первый собирает части в список, второй делает `String` из `&str`.

### Шаг 4: замена счётчика

Показание после замены нельзя сравнивать с предыдущим. Видов показаний два, а результатов сравнения три. Для «одно из
нескольких» есть `enum` (перечисление):

```rust
enum Kind {
    Ordinary,
    NewMeter,
}

struct Reading {
    day: String,
    value: u32,
    kind: Kind,
}

/// What the difference between two neighbouring readings means.
#[derive(Debug, PartialEq)]
enum Use {
    Units(u32),
    NewMeter,
    WentDown,
}

fn use_between(previous: &Reading, next: &Reading) -> Use {
    match next.kind {
        Kind::NewMeter => Use::NewMeter,
        Kind::Ordinary => match next.value.checked_sub(previous.value) {
            Some(units) => Use::Units(units),
            None => Use::WentDown,
        },
    }
}
```

Теперь `parse_line` принимает и третье слово. В условии `&&` означает «и», а `||` означает «или»:

```rust
fn parse_line(line: &str) -> Option<Reading> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 && parts[2] == "new" {
        Kind::NewMeter
    } else {
        return None;
    };
    match parts[1].parse::<u32>() {
        Ok(value) => Some(Reading {
            day: parts[0].to_string(),
            value,
            kind,
        }),
        Err(_) => None,
    }
}
```

А `report` и `highest` спрашивают `use_between`:

```rust
fn report(readings: &[Reading]) {
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        let text = match use_between(previous, next) {
            Use::Units(units) => format!("used {units}"),
            Use::NewMeter => "new meter".to_string(),
            Use::WentDown => "the reading went down".to_string(),
        };
        println!("{} .. {}: {text}", previous.day, next.day);
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.clone(), units));
            }
        }
    }
    best
}
```

```bash
cargo run -- readings.txt
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
highest: 150 units, up to 2026-03-31
```

- Вариант `enum` может нести данные: `Use::Units(u32)` несёт число, а `Use::WentDown` — ничего.
- `#[derive(Debug, PartialEq)]` просит компилятор дописать печать для отладки и сравнение на равенство: тестам нужно и
  то и другое.
- `format!` делает то же, что `println!`, но возвращает `String`.

> `enum` похож на меню с несколькими блюдами: вы выбираете ровно одно. Где сравнение не работает: по меню можно ничего
> не заказать или попросить «что-нибудь другое», а значение `enum` — всегда один из названных вариантов, и компилятор
> знает их все.

## 4. Сломайте

В `report` удалите ветку `Use::WentDown => ...` и соберите:

```bash
cargo build
```

```text
error[E0004]: non-exhaustive patterns: `Use::WentDown` not covered
  --> src/main.rs:67:26
   |
67 |         let text = match use_between(previous, next) {
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ pattern `Use::WentDown` not covered
   |
note: `Use` defined here
```

(Номера строк у вас могут быть другими.) В `match` должна быть ветка для каждого варианта. Так `enum` защищает будущее:
когда кто-то добавит четвёртый вариант, компилятор покажет каждое место, где о нём забыли. Верните ветку.

> Железнодорожный билет всегда держит вместе несколько подписанных данных — дату, вагон, место: это `struct`. Стопка
> билетов за год, которая растёт каждый месяц, — это `Vec`. А состояние билета — ровно одно из нескольких:
> действителен, использован или возвращён; это `enum`. Где сравнение не работает: на бумаге можно оставить строку пустой
> или приписать что-то на полях, а в Rust у каждого поля структуры свой тип, и оно должно быть заполнено.

## 5. Ваша очередь

Другая тема: таблица результатов забега. Пять функций в [`code/src/lib.rs`](code/src/lib.rs); типы `Outcome` и `Finish`
там уже есть. Вернитесь в папку курса:

```bash
cargo test -p basics -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md).

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

Здесь пока нет ничего дополнительного. Следующий блок, «Владение и память», объясняет `&`, перемещение и `clone`.
