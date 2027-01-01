# Основи

> **Спочатку потрібно:** [Вступ](../intro/uk.md).

Минулого разу програма брала два показники з командного рядка. Тепер показників багато, вони лежать у файлі, а
програма робить з них звіт: скільки витрачено за кожен період і коли витрачено найбільше.

**Нове тут:** `struct`, `enum`, `Vec`, цикл, `Option` у власній функції та текст.

## 1. Запустіть

У теці курсу:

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

Відкрийте [`code/data/readings.txt`](code/data/readings.txt): у кожному рядку день і показник, а слово `new`
означає, що лічильник замінили й новий почав з цього числа.

## 2. Передбачте

Відкрийте два інші файли, запишіть, що надрукує програма, і лише тоді запускайте.

```bash
cargo run -p basics -- blocks/basics/code/data/went-down.txt
cargo run -p basics -- blocks/basics/code/data/one-reading.txt
```

## 3. Зберіть

Продовжуйте у своєму пакеті `meterbook`. Повна програма кожного кроку лежить у [`code/examples`](code/examples)
(останнього кроку: [`code/src/main.rs`](code/src/main.rs)).

### Крок 1: показник має день і значення

Замініть увесь вміст `src/main.rs`:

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

- `struct` об'єднує кілька значень під одним іменем і кожному дає своє ім'я, **поле**. До поля звертаються
  крапкою: `first.day`.
- `String` є текстом, яким програма володіє. `"2026-01-31"` у лапках є незмінним шматком тексту, вшитим у програму;
  `String::from` робить з нього власну копію.
- Значення змінної не можна поміняти, доки ви не оголосите її як `let mut`. Повторний `let` з тим самим іменем створює нову змінну, навіть
  іншого типу (це називають затіненням, shadowing).
- Чисел є кілька типів: `u32` без знака, `i32` та `i64` зі знаком (бувають від'ємні), `f64` дробове.
- У Rust немає `null`. Коли значення може не бути, це видно з типу: `Option`, як у попередньому блоці.

### Крок 2: список і порівняння сусідів

Додайте функції, а `main` замініть:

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

- `vec![...]` створює `Vec`, список, який може рости. У нього всі елементи одного типу. Масив `[u32; 3]`, на відміну
  від нього, має сталу довжину.
- `&[Reading]` читайте так: «подивитися на список показників, не забираючи його». Тому в `main` пишемо
  `report(&readings)`. Такий погляд на частину або весь список називають **зрізом** (slice). Чому це важливо,
  розбирає наступний блок.
- `windows(2)` дає кожну пару сусідів по черзі: (0, 1), потім (1, 2). `for` проходить по них. `pair[0]` є першим
  у парі: нумерація починається з нуля.
- `if let Some(units) = ...` виконує блок, лише коли значення є. Це коротший `match` з однією цікавою гілкою.
- `(String, u32)` є **кортежем** (tuple): два значення різних типів разом. `Option<(String, u32)>` означає «може,
  є найбільший період, а може, порівнювати ще нічого». `match best` з `(_, most)` дістає друге значення кортежу.
- `best` спершу порожній, а далі запам'ятовує найбільший період з пройдених. Тому потрібен `let mut`.
- `.clone()` робить копію тексту, щоб `best` мав свій. Це коштує пам'яті й часу; у наступному блоці ви приберете
  цю копію. А поки що **клонуйте сміливо**.
- Останній вираз функції без `;` є результатом: `best` у `highest`. `if` і `match` теж вирази, тож їхнє значення
  можна покласти в змінну, як `is_higher`.

> **Помилка E0382, яку ви можете зустріти.** Якщо віддати функції сам список, а не `&список`, він **переміститься**
> у функцію, і старим іменем користуватися вже не можна:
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
> (`usize` є типом для довжин і номерів у списку: ціле число без знака.)
>
> Щоб виправити, приймайте `&[Reading]` і передавайте `&readings`. Чому Rust так робить, пояснює блок «Володіння та
> пам'ять», одразу після цього.

### Крок 3: прочитати файл

Замість трьох показників, вписаних у код, читаємо файл. Функцію `reading` приберіть.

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

Скопіюйте [`code/data/readings.txt`](code/data/readings.txt) до теки `meterbook` і запустіть:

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

Дві дивні речі: рядок з `new` пропущено, а далі звіт помилково каже, що показник упав. Крок 4 це виправить.

- `&str` є позиченим текстом: поглядом на чийсь рядок. `String` володіє своїм текстом і може рости. Обидва
  зберігають UTF-8, тож `len()` рахує **байти**, а не літери: `"Привіт".len()` дорівнює 12, а
  `"Привіт".chars().count()` дорівнює 6.
- `split_whitespace()` ділить рядок по пробілах, `lines()` ділить текст на рядки.
- `Vec::new()` і `push` будують список по одному елементу.
- `fs::read_to_string` читає весь файл. Як і `parse`, воно може не вдатися, тому повертає `Result`.
- `collect()` і `to_string()` тут ще **рецепт**: перший збирає частини в список, другий робить `String` із `&str`.

### Крок 4: заміна лічильника

Показник після заміни не можна порівнювати з попереднім. Різних видів показника два, а результатів порівняння
три. Для «одне з кількох» є `enum` (перелік):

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

`parse_line` тепер приймає ще й третє слово. `&&` в умові означає «і», а `||` означає «або»:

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

А `report` і `highest` питають `use_between`:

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

- Варіант `enum` може нести дані: `Use::Units(u32)` несе кількість, а `Use::WentDown` нічого.
- `#[derive(Debug, PartialEq)]` просить компілятор дописати друк для налагодження та порівняння на рівність:
  вони потрібні тестам.
- `format!` робить те саме, що `println!`, але повертає `String`.

> `enum` нагадує меню з кількома стравами: ви вибираєте рівно одну. Де порівняння не працює: у меню можна нічого не
> замовити чи попросити «щось інше», а значення `enum` завжди є одним із названих варіантів, і компілятор їх усі знає.

## 4. Зламайте

У `report` приберіть гілку `Use::WentDown => ...` і зберіть:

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

(Номери рядків у вас можуть бути іншими.) `match` мусить мати гілку для кожного варіанта. Так `enum` захищає
майбутнє: коли хтось додасть четвертий варіант, компілятор покаже кожне місце, де про нього забули. Поверніть гілку.

> Залізничний квиток завжди тримає разом кілька підписаних даних — дату, вагон, місце: це `struct`. Стос квитків за
> рік, до якого щомісяця додається новий, — це `Vec`. А стан квитка буває рівно одним із кількох — чинний, погашений
> чи повернутий: це `enum`. Де порівняння не працює: на паперовому бланку можна лишити рядок порожнім або дописати
> щось олівцем на полях, а в Rust кожне поле структури має свій тип і має бути заповнене.

## 5. Ваша черга

Інша тема: таблиця результатів забігу. П'ять функцій у [`code/src/lib.rs`](code/src/lib.rs); типи `Outcome` та
`Finish` там уже є. Поверніться до теки курсу:

```bash
cargo test -p basics -- --ignored
```

Застрягли? Є [підказки](hints.uk.md).

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

Тут поки що нічого додаткового. Наступний блок, «Володіння та пам'ять», пояснює `&`, переміщення та `clone`.
