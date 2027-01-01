# Владение и память

> **Сначала нужно:** Основы.

В прошлый раз отчёт брался из файла. Теперь программа умеет в этот файл писать: команда `add` добавляет показание и
проверяет, что оно не меньше предыдущего. По дороге вы узнаете, как Rust освобождает память без сборщика мусора и почему
компилятор отклоняет некоторые программы, которые на вид правильны.

**Коротко:** у каждого значения один владелец; другие могут его ненадолго **заимствовать**, и пока кто-то заимствует,
владелец не может значение сломать или выбросить.

**Новое здесь:** перемещение, заимствование через `&` и `&mut`, срезы, когда нужен `clone`.

> Представьте библиотечную книгу. Она записана на одного человека (владельца). Дать почитать её можно, и читателей может
> быть несколько, но пока её читают, никто не вырывает и не вклеивает страниц. Тот, кто вписывает пометки, держит книгу
> один. Где сравнение не работает: книгу можно потерять, а Rust проверяет всё до запуска и не даст программе с
> «потерянной книгой» скомпилироваться. Кроме того, настоящую книгу не копируют, а для значения есть `clone`.

## 1. Запустите

В папке курса сделайте копию файла, чтобы программа не меняла оригинал:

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

Откройте `target/book.txt`: в конце появилась строка `2026-05-31 180`.

## 2. Предскажите

Что напечатает каждая команда и изменится ли файл? Запишите, а потом запустите.

```bash
cargo run -p ownership -- target/book.txt add 2026-06-30 100
cargo run -p ownership -- target/book.txt add 2026-06-30 3 new
```

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Полная программа каждого шага лежит в [`code/examples`](code/examples), а
последнего — в [`code/src/main.rs`](code/src/main.rs). Скопируйте [`code/data/readings.txt`](code/data/readings.txt) к
себе.

### Шаг 1: `add` кладёт показание в список

```rust
fn add(readings: &mut Vec<Reading>, reading: Reading) {
    readings.push(reading);
}
```

`main` теперь принимает путь к файлу, а после него, если нужно, `add день значение`:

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

В отчёте новая строка, но файл пока не меняется. `&args[2..]` — это срез: взгляд на слова, начиная с третьего.
`join(" ")` склеивает их обратно в строку, которую `parse_line` уже умеет читать.

**Здесь два разных способа отдать значение.** Посмотрите на сигнатуру `add`:

- `reading: Reading` означает «отдайте мне показание». Оно **перемещается** в функцию, а `push` перемещает его дальше в
  список. Теперь показанием владеет список, и старым именем `reading` пользоваться нельзя.
- `readings: &mut Vec<Reading>` означает «одолжите мне список, чтобы я его изменила». Список остаётся у `main`, поэтому
  после вызова мы спокойно печатаем отчёт.

Три правила, из которых следует всё остальное:

1. У каждого значения один владелец: переменная, поле, элемент коллекции.
2. Когда владелец выходит из области видимости, значение уничтожается (drop), а его память освобождается.
3. Владение можно передать новому владельцу; старым именем после этого пользоваться нельзя.

Зачем так? Текст в `day` лежит в **куче** (heap): у владельца есть только маленький заголовок с указателем, длиной и
ёмкостью. Значения постоянного размера, такие как `u32`, могут лежать прямо на стеке. Если бы два имени считали себя
владельцами одного текста, его освободили бы дважды. Перемещение копирует заголовок и запрещает старое имя:

```rust
let a = String::from("hi");
let b = a;              // a move: only the header is copied, the text stays where it is
println!("{a}");        // error E0382: borrow of moved value: `a`
println!("{b}");
```

Типы, которые ничем в куче не владеют (числа, `bool`, `char`, ссылки `&T`, кортежи и массивы из них), имеют свойство
`Copy`: при `let b = a` копируются биты, и оба имени работают дальше. У вашего типа может быть
`#[derive(Clone, Copy)]`, если все его поля `Copy`; у типа с собственным кодом освобождения (`Drop`) — не может.
`clone()` — явное и, возможно, дорогое дублирование: новый буфер в куче. Берите его, когда нужны два независимых
значения, а не чтобы компилятор замолчал. Эти правила в миниатюре можно запустить из папки курса (не из `meterbook`):

```bash
cargo run -p ownership --example rules
```

### Шаг 2: сначала сравнить с последним

Показание не может уменьшиться, разве что после замены счётчика. `add` теперь говорит, добавила ли она:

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

В `main` ответ нужно проверить:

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

- `readings.last()` даёт `Option<&Reading>`: **заимствованное** последнее показание, если список не пуст. Это не копия.
- `use_between(last, &reading)` только смотрит на оба, поэтому принимает `&Reading`.
- `if` после шаблона в `match` — это дополнительное условие ветки (guard).
- Заимствование `last` заканчивается там, где его использовали в последний раз. Поэтому во второй ветке `push` разрешён.

### Шаг 3: сохранить файл

Если строку не удалось прочитать, записывать файл нельзя: пропущенная строка исчезла бы навсегда. Поэтому `parse_text`
теперь возвращает `Option`, а не пропускает плохие строки:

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

Теперь показание остаётся в файле:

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

Откройте `readings.txt`: в конце есть строка `2026-06-30 70`.

- `!` перед условием означает «не».
- `let Some(reading) = ... else { ... }` даёт имя значению, а когда его нет, выполняет блок, который обязан выйти.
- `add_and_save` получает `&mut Vec<Reading>` и передаёт его дальше в `add`: заимствованное можно заимствовать снова.
- `fs::write` заменяет файл целиком. Если посреди записи пропадёт питание, файл может повредиться; позже в курсе данные
  будут жить в базе.

### Шаг 4: убрать один `clone`

В `highest` сейчас есть `pair[1].day.clone()`: каждый раз, когда найден больший период, создаётся новый `String`. Клон
здесь не нужен, ведь день уже лежит в `readings`. Верните ссылку на него:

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

`as_str()` даёт взгляд `&str` на `String`, без копии. Отчёт печатает то же самое.

**Чего это стоило.** Результат теперь заимствован из `readings`, поэтому, пока вы его держите, список менять нельзя.
Попробуйте на время заменить `report(&readings);` в `main` на:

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

`{:?}` печатает значение в отладочном виде: так видно и `Some(...)`.

С `clone` эта же программа компилировалась бы: копия была бы своей. Это обычный компромисс: копия даёт свободу и стоит
памяти, заимствование дёшево, но держит владельца. Верните `report(&readings);` на место.

[Что происходит со значением при передаче и заимствовании](pictures.yaml#borrow-rules)

> Если вы отдали кому-то свой единственный бумажный блокнот, он теперь там, и прочитать в нём вы уже ничего не можете —
> это перемещение (move). Если продиктовали номер телефона, он есть у обоих — это Copy. А если сняли ксерокопию всего
> блокнота, у каждого свой экземпляр для пометок, хотя это стоило времени и бумаги, — это clone. Где сравнение не
> работает: в жизни можно забыть, что блокнот отдан, и всё равно за ним потянуться, а Rust остановит вас ещё до запуска
> программы.

## 4. Сломайте

На время перепишите `add` так, чтобы она запомнила ссылку на последнее показание, добавила новое и напечатала старое:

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

(Номера строк у вас могут быть другими.) Почему компилятор против? У `push` может не быть места в старом буфере. Тогда
он копирует все элементы в больший, а старый освобождает, и `last` остаётся указывать в пустоту:

```text
Before the push: room for 3 readings, and all 3 are taken.

  readings ──> [ pointer | length 3 | capacity 3 ]
                    │
                    ▼
                 [ r1 ][ r2 ][ r3 ]
                               ▲
  last ────────────────────────┘

After the push: there was no room, so the elements moved and the old buffer was freed.

  readings ──> [ pointer | length 4 | capacity 6 ]
                    │
                    ▼
                 [ r1 ][ r2 ][ r3 ][ r4 ][    ][    ]

                 [ freed memory ]
                               ▲
  last ────────────────────────┘   points into nothing
```

Буфер растёт не при каждом `push`: пока место есть, он остаётся где был. Но компилятор должен быть прав **всегда**,
поэтому запрещает это каждый раз. Запустите пример `rules` и посмотрите, как ёмкость прыгает с 3 на 6.

**Исправить** можно, не удерживая ссылку: сначала скопируйте то, что нужно (`let before = last.value;`, ведь `u32` —
`Copy`), а потом `push` и печать `before`. Или напечатайте до `push`. Прежде чем идти дальше, верните функцию `add` из
шага 2.

### Всё о заимствовании в одном месте

- `&T` — общая ссылка: читать можно, и таких ссылок может быть много одновременно.
- `&mut T` — исключительная ссылка: читать и писать, и никакая другая ссылка на те же данные в это время не
  используется.
- Заимствование заканчивается на **последнем использовании**, а не в конце блока.

| Код | Когда возникает | Первая строка сообщения |
| --- | --- | --- |
| E0382 | вы используете то, что уже перемещено | borrow of moved value: `a` |
| E0499 | два `&mut` на одно и то же одновременно | cannot borrow `list` as mutable more than once at a time |
| E0502 | `&mut`, пока живёт `&` (или наоборот) | cannot borrow `readings` as mutable because it is also borrowed as immutable |
| E0505 | вы перемещаете то, что заимствовано | cannot move out of `name` because it is borrowed |
| E0507 | вы забираете значение из-под ссылки, как `names[0]` | cannot move out of index of `Vec<String>` |
| E0596 | вы меняете переменную без `mut` | cannot borrow `list` as mutable, as it is not declared as mutable |

`rustc --explain E0502` показывает объяснение с примером. Читайте сообщение целиком: компилятор рисует, где
заимствование началось, где ему помешали и где оно ещё используется.

**Срезы.** `&[T]` — это указатель и длина: взгляд на часть массива или `Vec`. `&str` — то же самое для текста в UTF-8.
Принимайте в параметрах срезы (`&str`, а не `&String`, `&[T]`, а не `&Vec<T>`): тогда функция подойдёт большему числу
вызывающих. Текст режут по **байтовым** позициям, и `&"Привіт"[0..1]` паникует
(`end byte index 1 is not a char boundary`), потому что позиция 1 находится внутри буквы.

## 5. Ваша очередь

Пять задач на другие темы, среди них плейлист, в [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p ownership -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

Следующий блок курса — «Обработка ошибок». «Владение: глубже» рассказывает о времени жизни, `Box`, `Rc`, `Arc`, ячейках,
`Cow`, преобразованиях и `Pin`: он идёт позже, после блока «Трейты и типы».
