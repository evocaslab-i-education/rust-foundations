# Идиомы и безопасность типов

> **Сначала нужно:** Тестирование.

Программа молча принимает `add 31.12.2026 60`. Это ведь день, просто записанный иначе. Вред всплывёт через несколько
недель и в другой команде. В этом блоке такие ошибки переедут к входной двери, а некоторые и вовсе исчезнут из
программы: они перестанут компилироваться.

**Коротко:** проверяйте входные данные **один раз**, там, где они входят, и храните результат в типе, который не вмещает
ничего неверного. Дальше ни одной функции не нужно спрашивать снова.

**Новое здесь:** собственный тип вокруг текста или числа (**newtype**), приватные поля, шаблоны срезов, команды как
enum, «parse, don't validate».

## 1. Запустите

Сначала вред. В вашем `meterbook`, каким он был в конце прошлого раза, с копией показаний:

```bash
cp readings.txt copy.txt
cargo run -- copy.txt add 31.12.2026 60
cargo run -- copy.txt months
```

С показаниями курса программа печатает:

```text
2026-01: 62
2026-02: 123
2026-03: 131
2026-04: 33
31.12.2: 19
most in: 2026-03, 2026-02
```

Месяц по имени `31.12.2`. Ни один тест не упал, ошибки не было, а файл испорчен. Теперь программа этого блока, в папке
курса и со свежим файлом:

```bash
mkdir -p target
cp blocks/idioms/code/data/readings.txt target/idioms.txt
cargo run -p idioms -- target/idioms.txt add 31.12.2026 60
```

```text
error: `31.12.2026` is not a day, write it as 2026-03-31
```

## 2. Предскажите

Последнее показание в файле — `2026-04-26 41`. Что ответит каждая команда? Запишите три строки, а потом запустите.

```bash
cargo run -p idioms -- target/idioms.txt add 2027-02-29 60
cargo run -p idioms -- target/idioms.txt add 2026-04-26 60
cargo run -p idioms -- no-such-file.txt cost x
```

<details>
<summary>Ответы</summary>

```text
error: `2027-02-29` is not a day, write it as 2026-03-31
error: not added: there is already a reading of 2026-04-26
error: `x` is not a price
```

2027 год не високосный. В третьей команде неверны две вещи, файл и цена. Названа цена, потому что теперь программа
читает всю команду **до** того, как коснуться файла.

</details>

## 3. Соберите

Продолжайте в своём `meterbook`. Готовая библиотека — это [`code/src/meterbook.rs`](code/src/meterbook.rs), а рядом с
ней [`day.rs`](code/src/meterbook/day.rs) и [`price.rs`](code/src/meterbook/price.rs).

### Шаг 1: день, который всегда день

`day: String` вмещает что угодно: `31.12.2026`, `yesterday`, пустоту. Поэтому дайте дню собственный тип, в новом файле
`src/day.rs`:

```rust
use std::fmt;

/// A day of the calendar, written as `2026-03-31`. The only way to get one is [`Day::parse`].
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Day(String);

impl Day {
    /// `None` when `text` is not written like `2026-03-31`, or when there is no such day.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts[..] else {
            return None;
        };
        let year = number(year, 4)?;
        let month = number(month, 2)?;
        let day = number(day, 2)?;
        if day == 0 || day > days_in(year, month)? {
            return None;
        }
        Some(Self(text.to_string()))
    }

    /// The month of this day, `2026-03`.
    #[must_use]
    pub fn month(&self) -> &str {
        &self.0[..7]
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A number of exactly `length` digits.
fn number(text: &str, length: usize) -> Option<u32> {
    if text.len() != length || !text.chars().all(|sign| sign.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok()
}

fn days_in(year: u32, month: u32) -> Option<u32> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => Some(29),
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        _ => None,
    }
}
```

- `struct Day(String)` — это **newtype**: одно значение в обёртке с именем. Во время работы программы она ничего не
  стоит.
- Перед `String` нет `pub`. Вне этого файла никто не напишет `Day("whenever".to_string())`: дверь одна, `parse`, а
  `parse` проверяет. Значит, у кого в руках `Day`, у того настоящий день.
- `let [year, month, day] = parts[..] else` разбирает список на части, если в нём ровно три элемента.
- `month()` может просто взять первые семь байтов. Вопроса «а если текст короче?» больше нет.
- `PartialOrd` сравнивает тексты слева направо. В такой записи, когда год впереди, а цифр всегда две, более поздний день —
  это и больший текст.

В `lib.rs` добавьте `pub mod day;` и `use day::Day;`, а поле измените на `day: Day`. Теперь соберите, и пусть вас ведут
ошибки: каждая называет место, где за день принимали какой-то текст. В `parse_line`, перед значением:

```rust
    let Some(day) = Day::parse(parts[0]) else {
        return Err(LineError::NotADay(parts[0].to_string()));
    };
```

`LineError` получает вариант `NotADay(String)`, а `reason` — текст для него. `highest` и `uses` возвращают `&Day` вместо
`&str`; `.as_str()` там исчезает. А `by_month` теряет свой аварийный выход:

```rust
        *months.entry(day.month()).or_insert(0) += units;
```

Дни теперь можно сравнивать, поэтому ещё одно правило стоит одной строки. В `add`, первой веткой:

```rust
        Some(last) if reading.day <= last.day => Err(AppError::NotLater(last.day.clone())),
```

(и к нему новый вариант `NotLater(Day)` в `AppError`, текст в `describe` и код 2.)

В ваших тестах дни записаны как `a` и `b`. Теперь они падают, и правильно делают: это уже не день. Дайте им настоящие. А
один тест можно удалить, тот, что про слишком короткий день. То, от чего он защищал, больше не может случиться.

### Шаг 2: числа, которые не перепутать

```rust
pub struct Steps {
    pub low: u32,
    pub limit: u32,
    pub high: u32,
}
```

Два из них — копейки, одно — единицы, но для компилятора все три одинаковы. Кто переставит `limit` и `high`, получит
неверный счёт и ни одной ошибки. В `price.rs` уже есть `Money`; дайте имя и единицам:

```rust
/// How much was used between two readings.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Units(pub u32);
```

```rust
pub struct Steps {
    pub low: Money,
    pub limit: Units,
    pub high: Money,
}
```

`Flat` получает `pub each: Money`, а `cost` и `line` принимают `units: Units`. Внутри `.0` даёт само число:

```rust
    fn cost(&self, units: Units) -> Money {
        let cheap = units.0.min(self.limit.0);
        let rest = units.0 - cheap;
        Money(self.low.0 * u64::from(cheap) + self.high.0 * u64::from(rest))
    }
```

Здесь поле **имеет** `pub`: количеством может быть любое число, поэтому проверять нечего. Всю работу делает само имя.
`parse_price` теперь разбирает слово так же, как `Day::parse`:

```rust
    let parts: Vec<&str> = word.split('/').collect();
    match parts[..] {
        [each] => Ok(Box::new(Flat {
            each: Money(parse_number(each, word)?.into()),
        })),
        [low, limit, high] => Ok(Box::new(Steps {
            low: Money(parse_number(low, word)?.into()),
            limit: Units(parse_number(limit, word)?),
            high: Money(parse_number(high, word)?.into()),
        })),
        _ => Err(AppError::Price(word.to_string())),
    }
```

`.into()` превращает `u32` в `u64`, который хранит `Money`.

### Шаг 3: команда как значение

`run` обросла условиями, по одному на команду: `args.len() > 2 && args[1] == "cost"`, `args.len() == 2 && ...`. Сделайте
с командой то же, что с днём: прочитайте её один раз и получите правильное значение.

```rust
/// What the user wants, with everything it needs already checked.
enum Command {
    Report,
    Add(Reading),
    Cost(Vec<Box<dyn Price>>),
    Months,
}

/// Turn the words after the file name into a command. What is wrong is refused here.
fn parse_command(words: &[String], clock: &dyn Clock) -> Result<Command, AppError> {
    let Some((name, rest)) = words.split_first() else {
        return Ok(Command::Report);
    };
    match name.as_str() {
        "add" => Ok(Command::Add(parse_reading(rest, clock)?)),
        "cost" if !rest.is_empty() => {
            let prices: Result<Vec<_>, AppError> =
                rest.iter().map(|word| parse_price(word)).collect();
            Ok(Command::Cost(prices?))
        }
        "months" if rest.is_empty() => Ok(Command::Months),
        _ => Err(AppError::Usage),
    }
}
```

`parse_reading` — это первая половина прежней `add_and_save`:

```rust
/// The reading that `words` describe. The word `today` stands for the day.
fn parse_reading(words: &[String], clock: &dyn Clock) -> Result<Reading, AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    parse_line(&words.join(" ")).map_err(AppError::Input)
}
```

А `run` теперь можно читать вслух:

```rust
pub fn run(args: &[String], clock: &dyn Clock) -> Result<Vec<String>, AppError> {
    let Some((path, words)) = args.split_first() else {
        return Err(AppError::Usage);
    };
    let command = parse_command(words, clock)?;
    let mut readings = load(path)?;
    match command {
        Command::Report => Ok(report(&readings)),
        Command::Add(reading) => {
            add(&mut readings, reading)?;
            save(path, &readings)?;
            Ok(report(&readings))
        }
        Command::Cost(prices) => Ok(show_cost(&readings, &prices)),
        Command::Months => Ok(show_months(&readings)),
    }
}
```

`show_cost(readings: &[Reading], prices: &[Box<dyn Price>])` и `show_months(readings: &[Reading])` теперь возвращают
обычный `Vec<String>`. `Result` они потеряли, потому что ломаться там уже нечему. Это и есть награда: ошибки переехали
на край, а внутри стало просто. Идея называется **parse, don't validate** («разбирай, а не только проверяй»): не просто
посмотреть, хороши ли данные, а превратить их в тип, который это доказывает.

> В гардеробе вы один раз сдаёте пальто и получаете номерок. Потом никто не спрашивает, ваше ли пальто: доказательство —
> номерок. `Day` тоже такой номерок: иметь его можно, только если кто-то уже посмотрел. Где сравнение не работает:
> номерок можно подделать, а мимо приватного поля компилятор не пропустит никого.

## 4. Сломайте

Попробуйте обойти проверку. В `parse_line` напишите

```rust
    let day = Day(parts[0].to_string());
```

```text
error[E0423]: cannot initialize a tuple struct which contains private fields
```

Как бы кто-то ни спешил, в этом файле пути мимо `parse` нет. Верните как было, а затем удалите в `run` строку
`Command::Months => ...`:

```text
error[E0004]: non-exhaustive patterns: `Command::Months` not covered
```

В прежней цепочке из `if` забытую команду никто бы не заметил. Поэтому в этом `match` и нет ветки `_`: когда вы добавите
команду, компилятор покажет каждое место, которое должно о ней знать. И это верните.

## Короткие правила

- Текст снаружи (аргументы, файлы, запросы) становится вашим собственным типом **на краю**. Внутри работают только с
  этими типами.
- Приватное поле и `parse`, когда разрешены не все значения. Публичное поле, когда важно только имя.
- Состояния, которые исключают друг друга, кладите в `enum`, каждое с нужными ему данными. Три `bool` дают восемь
  комбинаций, и большинство из них не имеет смысла.
- В `match` по собственному enum называйте все варианты, а не пишите `_`.
- Не оборачивайте всё подряд. Newtype стоит того, когда перепутать легко и дорого: идентификаторы, единицы измерения,
  деньги, проверенный текст. Индекс в цикле может оставаться `usize`.

Часто нужный тип уже существует: `Day` в крейте для дат лучше нашего. Поищите, прежде чем писать свой.

## 5. Ваша очередь

Пять задач о кинотеатре, в [`code/src/lib.rs`](code/src/lib.rs): адрес почты, место в зале, возврат денег, бронь с тремя
состояниями и команды человека за кассой.

```bash
cargo test -p idioms -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

По желанию: «Идиомы: глубже» (состояния, которые проверяет компилятор, строители, как забрать значение из-под `&mut`,
`impl Trait` и что нужно библиотеке, на которой строят другие). Откройте, когда ваш код будет вызывать кто-то другой.
