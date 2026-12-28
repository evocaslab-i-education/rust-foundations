# Володіння та пам'ять

> **Спочатку потрібно:** [Основи](../basics/uk.md).

Минулого разу звіт брався з файлу. Тепер програма вміє в цей файл писати: команда `add` додає показник і перевіряє,
чи він не менший за попередній. Дорогою ви дізнаєтеся, як Rust звільняє пам'ять без збирача сміття і чому
компілятор відхиляє деякі програми, які на вигляд правильні.

**Коротко:** кожне значення має одного власника; інші можуть його ненадовго **позичити**, і поки хтось позичив,
власник не може значення зламати чи викинути.

**Нове тут:** переміщення, позичання `&` і `&mut`, зрізи, коли потрібен `clone`.

> Уявіть бібліотечну книжку. Вона записана на одну людину (власника). Дати почитати можна, і читачів може бути
> кілька, але поки її читають, ніхто не вириває й не вклеює сторінок. Той, хто вписує нотатки, бере книжку сам-один.
> Де порівняння не працює: книжку можна загубити, а Rust перевіряє все до запуску й не дасть програмі з
> «загубленою книжкою» скомпілюватися. Крім того, справжню книжку не копіюють, а значення можна `clone`.

## 1. Запустіть

У теці курсу зробіть копію файлу, щоб програма не змінювала оригінал:

```bash
mkdir -p target
cp blocks/ownership/code/data/readings.txt target/book.txt
cargo run -p ownership -- target/book.txt add 2026-05-31 180
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
2026-04-30 .. 2026-05-31: used 115
highest: 150 units, up to 2026-03-31
```

Відкрийте `target/book.txt`: у кінці з'явився рядок `2026-05-31 180`.

## 2. Передбачте

Що надрукує кожна команда і чи зміниться файл? Запишіть, а тоді запустіть.

```bash
cargo run -p ownership -- target/book.txt add 2026-06-30 100
cargo run -p ownership -- target/book.txt add 2026-06-30 3 new
```

## 3. Зберіть

Далі у своєму пакеті `meterbook`. Повна програма кожного кроку лежить у [`code/examples`](code/examples), а
останнього: [`code/src/main.rs`](code/src/main.rs). Скопіюйте
[`code/data/readings.txt`](code/data/readings.txt) до себе.

### Крок 1: `add` кладе показник у список

```rust
fn add(readings: &mut Vec<Reading>, reading: Reading) {
    readings.push(reading);
}
```

`main` тепер приймає шлях до файлу, а після нього ще `add день значення`:

```rust
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let mut readings = match fs::read_to_string(&args[0]) {
        Ok(text) => parse_text(&text),
        Err(error) => {
            eprintln!("cannot read {}: {error}", args[0]);
            return;
        }
    };
    if args.len() > 1 {
        match parse_line(&args[2..].join(" ")) {
            Some(reading) => add(&mut readings, reading),
            None => eprintln!("give a day, a value and, after a replacement, the word new"),
        }
    }
    report(&readings);
}
```

```bash
cargo run -- readings.txt add 2026-05-31 180
```

Звіт має новий рядок, але файл ще не змінюється. `&args[2..]` є зрізом: поглядом на слова, починаючи з третього.
`join(" ")` склеює їх назад у рядок, який уже вміє читати `parse_line`.

**Тут два різні способи віддати значення.** Погляньте на сигнатуру `add`:

- `reading: Reading` означає «віддайте мені показник». Він **переміщується** в функцію, а `push` переміщує його
  далі в список. Тепер власник показника це список, і старим іменем `reading` користуватися не можна.
- `readings: &mut Vec<Reading>` означає «позичте мені список, щоб змінити». Список лишається у `main`, тому після
  виклику ми спокійно друкуємо звіт.

Три правила, з яких усе випливає:

1. Кожне значення має одного власника: змінну, поле, елемент колекції.
2. Коли власник виходить з області видимості, значення знищується (drop), а його пам'ять звільняється.
3. Володіння можна передати новому власнику; старим іменем після цього користуватися не можна.

Навіщо так? Текст у `day` лежить у **купі** (heap): біля власника є лише маленький заголовок із вказівником,
довжиною та місткістю. Значення сталого розміру, як `u32`, можуть лежати прямо на стеку. Якби два імені вважали
себе власниками одного тексту, його звільнили б двічі. Переміщення копіює заголовок і забороняє старе ім'я:

```rust
let a = String::from("hi");
let b = a;              // a move: only the header is copied, the text stays where it is
println!("{a}");        // error E0382: borrow of moved value: `a`
println!("{b}");
```

Типи, які нічим у купі не володіють (числа, `bool`, `char`, посилання `&T`, кортежі й масиви з них), мають
властивість `Copy`: при `let b = a` біти копіюються, і обидва імені працюють далі. Свій тип може мати
`#[derive(Clone, Copy)]`, якщо всі його поля `Copy`; тип із власним кодом звільнення (`Drop`) не може. `clone()`
є явним і, можливо, дорогим дублюванням: новий буфер у купі. Беріть його, коли потрібні два незалежні значення, а не
щоб компілятор замовк. Ці правила в мініатюрі можна запустити з теки курсу (не з `meterbook`):

```bash
cargo run -p ownership --example rules
```

### Крок 2: спершу порівняти з останнім

Показник не може зменшитися, окрім як після заміни лічильника. `add` тепер каже, чи додав:

```rust
#[derive(Debug, PartialEq)]
enum Added {
    Yes,
    WentDown,
}

/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Added {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => Added::WentDown,
        _ => {
            readings.push(reading);
            Added::Yes
        }
    }
}
```

У `main` відповідь треба перевірити:

```rust
            Some(reading) => {
                if add(&mut readings, reading) == Added::WentDown {
                    eprintln!("not added: the value is smaller than the last one");
                }
            }
```

```bash
cargo run -- readings.txt add 2026-06-30 60
```

```text
not added: the value is smaller than the last one
```

- `readings.last()` дає `Option<&Reading>`: **позичений** останній показник, якщо список не порожній. Це не копія.
- `use_between(last, &reading)` лише дивиться на обидва, тому бере `&Reading`.
- `if` після зразка в `match` є додатковою умовою гілки (guard).
- Позика `last` закінчується там, де її востаннє використано. Тому в другій гілці `push` дозволено.

### Крок 3: зберегти файл

Якщо рядок не вдалося прочитати, записувати файл не можна: пропущений рядок зник би назавжди. Тому `parse_text`
тепер повертає `Option`, а не пропускає погані рядки:

```rust
/// All readings, or `None` when some line is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Option<Vec<Reading>> {
    let mut readings = Vec::new();
    for line in text.lines() {
        let Some(reading) = parse_line(line) else {
            eprintln!("not a reading: {line}");
            return None;
        };
        readings.push(reading);
    }
    Some(readings)
}

fn to_line(reading: &Reading) -> String {
    match reading.kind {
        Kind::Ordinary => format!("{} {}\n", reading.day, reading.value),
        Kind::NewMeter => format!("{} {} new\n", reading.day, reading.value),
    }
}

fn to_text(readings: &[Reading]) -> String {
    let mut text = String::new();
    for reading in readings {
        text.push_str(&to_line(reading));
    }
    text
}

fn load(path: &str) -> Option<Vec<Reading>> {
    match fs::read_to_string(path) {
        Ok(text) => parse_text(&text),
        Err(error) => {
            eprintln!("cannot read {path}: {error}");
            None
        }
    }
}

/// Add the reading that `words` describe and save the file. `false` when nothing was saved.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> bool {
    let Some(reading) = parse_line(&words.join(" ")) else {
        eprintln!("give a day, a value and, after a replacement, the word new");
        return false;
    };
    if add(readings, reading) == Added::WentDown {
        eprintln!("not added: the value is smaller than the last one");
        return false;
    }
    if let Err(error) = fs::write(path, to_text(readings)) {
        eprintln!("cannot write {path}: {error}");
        return false;
    }
    true
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let path = &args[0];
    let Some(mut readings) = load(path) else {
        return;
    };
    if args.len() > 1 && !add_and_save(path, &mut readings, &args[2..]) {
        return;
    }
    report(&readings);
}
```

Тепер показник лишається у файлі:

```bash
cargo run -- readings.txt add 2026-06-30 70
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
2026-04-30 .. 2026-06-30: used 5
highest: 150 units, up to 2026-03-31
```

Відкрийте `readings.txt`: у кінці є рядок `2026-06-30 70`.

- `!` перед умовою означає «не».
- `let Some(reading) = ... else { ... }` дає ім'я значенню, а коли його немає, виконує блок, який мусить вийти.
- `add_and_save` отримує `&mut Vec<Reading>` і передає його далі в `add`: позичене можна позичити знову.
- `fs::write` замінює файл цілком. Якщо посеред запису зникне живлення, файл може зіпсуватися; пізніше в курсі
  дані житимуть у базі.

### Крок 4: прибрати один `clone`

У `highest` зараз є `pair[1].day.clone()`: щоразу, коли знайдено більший період, створюється новий `String`. Клон
тут не потрібен, бо день уже лежить у `readings`. Поверніть посилання на нього:

```rust
/// The day that ends the period with the most units, borrowed from `readings`.
fn highest(readings: &[Reading]) -> Option<(&str, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.as_str(), units));
            }
        }
    }
    best
}
```

`as_str()` дає погляд `&str` на `String`, без копії. Звіт друкує те саме.

**Що це коштувало.** Результат тепер позичений із `readings`, тож поки ви його тримаєте, список не можна міняти.
Спробуйте тимчасово замінити `report(&readings);` у `main` на:

```rust
    let best = highest(&readings);
    if let Some(extra) = parse_line("2026-12-31 999") {
        add(&mut readings, extra);
    }
    println!("{best:?}");
    report(&readings);
```

```text
error[E0502]: cannot borrow `readings` as mutable because it is also borrowed as immutable
```

`{:?}` друкує значення в налагоджувальному вигляді: так видно й `Some(...)`.

З `clone` ця сама програма компілювалася б: копія була б своя. Це звичайний компроміс: копія дає свободу й коштує
пам'яті, позика дешева, але тримає власника. Поверніть `report(&readings);` на місце.

[Що стається зі значенням під час передачі та позичання](pictures.yaml#borrow-rules)

> Якщо ви віддали другові свій єдиний паперовий записник, він тепер у нього, а ви в ньому вже не почитаєте — це
> переміщення (move). Якщо продиктували короткий номер телефону, він є в обох — це Copy. А якщо зняли ксерокопію
> всього записника, у кожного свій окремий примірник, хоч це коштувало часу й паперу — це clone. Де порівняння не
> працює: у житті можна забути, що віддав записник, і полізти за ним у рюкзак, а Rust зупинить вас ще до запуску
> програми.

## 4. Зламайте

Тимчасово перепишіть `add` так, щоб запам'ятати посилання на останній показник, додати новий і надрукувати старий:

```rust
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Added {
    let last = &readings[readings.len() - 1];
    readings.push(reading);
    println!("the value before was {}", last.value);
    Added::Yes
}
```

```text
error[E0502]: cannot borrow `*readings` as mutable because it is also borrowed as immutable
  --> src/main.rs:41:5
   |
40 |     let last = &readings[readings.len() - 1];
   |                 -------- immutable borrow occurs here
41 |     readings.push(reading);
   |     ^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
42 |     println!("the value before was {}", last.value);
   |                                         ---------- immutable borrow later used here
```

(Номери рядків у вас можуть бути іншими.) Чому компілятор проти? `push` може не мати місця в старому буфері. Тоді він копіює всі елементи в більший, а старий
звільняє, і `last` лишається вказувати в порожнечу:

```text
До push: місця на 3 показники, і всі 3 зайняті.

  readings ──> [ вказівник | довжина 3 | місткість 3 ]
                    │
                    ▼
                 [ r1 ][ r2 ][ r3 ]
                               ▲
  last ────────────────────────┘

Після push: місця не було, тож елементи переїхали, а старий буфер звільнено.

  readings ──> [ вказівник | довжина 4 | місткість 6 ]
                    │
                    ▼
                 [ r1 ][ r2 ][ r3 ][ r4 ][    ][    ]

                 [ звільнена пам'ять ]
                               ▲
  last ────────────────────────┘   вказує в нікуди
```

Ростуть не всі `push`: поки місце є, буфер стоїть на місці. Але компілятор мусить бути правим **завжди**, тому
забороняє це щоразу. Запустіть приклад `rules` і подивіться, як місткість стрибає з 3 на 6.

**Виправити** можна, не тримаючи посилання: спершу скопіюйте те, що потрібно (`let before = last.value;`, бо `u32`
є `Copy`), а тоді `push` і друк `before`. Або надрукуйте до `push`. Перш ніж іти далі, поверніть
функцію `add` із кроку 2.

### Усе про позичання в одному місці

- `&T` є спільним посиланням: читати можна, і таких може бути багато одночасно.
- `&mut T` є винятковим посиланням: читати й писати, і жодне інше посилання на ті самі дані в цей час не вживається.
- Позика закінчується на **останньому використанні**, а не в кінці блоку.

| Код | Коли трапляється | Перший рядок повідомлення |
| --- | --- | --- |
| E0382 | користуєтеся тим, що вже переміщено | borrow of moved value: `a` |
| E0499 | два `&mut` на те саме водночас | cannot borrow `list` as mutable more than once at a time |
| E0502 | `&mut`, поки живе `&` (або навпаки) | cannot borrow `readings` as mutable because it is also borrowed as immutable |
| E0505 | переміщуєте те, що позичено | cannot move out of `name` because it is borrowed |
| E0507 | забираєте значення з-під посилання, як `names[0]` | cannot move out of index of `Vec<String>` |
| E0596 | змінюєте змінну без `mut` | cannot borrow `list` as mutable, as it is not declared as mutable |

`rustc --explain E0502` показує пояснення з прикладом. Читайте повідомлення цілком: компілятор малює, де позика
почалася, де завадили і де позику ще вживають.

**Зрізи.** `&[T]` є вказівником і довжиною: поглядом на частину масиву чи `Vec`. `&str` є тим самим для тексту в
UTF-8. Приймайте в параметрах зрізи (`&str` замість `&String`, `&[T]` замість `&Vec<T>`): тоді функцію можна
викликати з більшою кількістю типів. Текст ріжуть за **байтовими** позиціями, і `&"Привіт"[0..1]` панікує
(`end byte index 1 is not a char boundary`), бо перша позиція всередині літери.

## 5. Ваша черга

П'ять задач на інші теми, серед них плейлист, у [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p ownership -- --ignored
```

Застрягли? Є [підказки](hints.uk.md), відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

Наступний блок курсу «Обробка помилок». «Володіння: глибше» розповідає про часи життя, `Box`, `Rc`, `Arc`, комірки,
`Cow`, перетворення та `Pin`: пройдіть його перед блоком «Трейти й типи», бо той на нього спирається.
