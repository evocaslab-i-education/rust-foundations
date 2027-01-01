# Обработка ошибок

> **Сначала нужно:** Владение и память.

В прошлый раз программа научилась добавлять показание в файл. Теперь кто-то открывает этот файл в редакторе и портит
строку. Программа должна сказать, какая это строка и что с ней не так, а скрипту, который её запустил, сообщить о
неудаче.

**Коротко:** в Rust нет исключений. Операция, которая может не удаться, **возвращает** значение: либо результат, либо
ошибку, — и компилятор не даёт забыть на него посмотреть.

**Новое здесь:** `Result`, оператор `?`, собственный `enum` ошибок, коды выхода.

## 1. Запустите

В папке курса:

```bash
cargo run -p errors -- blocks/errors/code/data/damaged.txt
```

```text
error: line 3: `14x0` is not a value
```

Программа завершилась с **кодом выхода** 2: это число, которое программа оставляет после себя, когда заканчивается. 0
означает успех, всё остальное — неудачу. Посмотреть его можно сразу после команды: `echo $?` (в PowerShell —
`echo $LASTEXITCODE`).

## 2. Предскажите

Что напечатает каждая команда и с каким кодом выхода? Запишите, а потом запустите.

```bash
cargo run -p errors -- blocks/errors/code/data/readings.txt
cargo run -p errors -- no-such-file.txt
```

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Полная программа каждого шага лежит в [`code/examples`](code/examples), а
последнего — в [`code/src/main.rs`](code/src/main.rs). Скопируйте к себе два файла, заменив старый `readings.txt`:
[`code/data/readings.txt`](code/data/readings.txt) и [`code/data/damaged.txt`](code/data/damaged.txt).

На каждом шаге то, что у вас уже есть (функцию или `enum` с таким же именем), нужно **заменить**, а новое — добавить.
То, чего шаг не показывает, остаётся как было.

### Шаг 1: плохая строка объясняет, что с ней

До сих пор `parse_line` отвечала `None`: «показания нет». А почему — не говорила. `Option` умеет сказать «ничего нет»,
но места для причины в нём нет. Тип, в котором есть место для причины, — это `Result<T, E>`: он равен либо `Ok(value)`
со значением типа `T`, либо `Err(error)` с ошибкой типа `E`. Вы встречали его в `parse` и `read_to_string`; теперь его
возвращает ваша собственная функция.

Сначала причины, по варианту на каждую, и слова для них:

```rust
/// Why a line is not a reading.
#[derive(Debug, PartialEq)]
enum LineError {
    WrongWords,
    NotANumber(String),
    NotNew(String),
}

fn reason(error: &LineError) -> String {
    match error {
        LineError::WrongWords => "expected a day, a value and maybe the word new".to_string(),
        LineError::NotANumber(word) => format!("`{word}` is not a value"),
        LineError::NotNew(word) => format!("`{word}` should be `new`"),
    }
}
```

`match` по заимствованной `&LineError` отдаёт и данные заимствованными: `word` имеет тип `&String`. Теперь `parse_line`:

```rust
fn parse_line(line: &str) -> Result<Reading, LineError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 {
        if parts[2] != "new" {
            return Err(LineError::NotNew(parts[2].to_string()));
        }
        Kind::NewMeter
    } else {
        return Err(LineError::WrongWords);
    };
    let Ok(value) = parts[1].parse::<u32>() else {
        return Err(LineError::NotANumber(parts[1].to_string()));
    };
    Ok(Reading {
        day: parts[0].to_string(),
        value,
        kind,
    })
}
```

`return Err(...)` сразу выходит из функции с ошибкой. Оба места, которые вызывают `parse_line`, теперь должны
разбирать `Result`:

```rust
/// All readings, or `None` when some line is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Option<Vec<Reading>> {
    let mut readings = Vec::new();
    for line in text.lines() {
        match parse_line(line) {
            Ok(reading) => readings.push(reading),
            Err(error) => {
                eprintln!("not a reading: {line}: {}", reason(&error));
                return None;
            }
        }
    }
    Some(readings)
}

/// Add the reading that `words` describe and save the file. `false` when nothing was saved.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> bool {
    let reading = match parse_line(&words.join(" ")) {
        Ok(reading) => reading,
        Err(error) => {
            eprintln!("{}", reason(&error));
            return false;
        }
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
```

```bash
cargo run -- damaged.txt
```

```text
not a reading: 2026-03-31 14x0: `14x0` is not a value
```

```bash
cargo run -- readings.txt add 2026-05-31 sixty
```

```text
`sixty` is not a value
```

> **Если забыть посмотреть.** `Result`, который никто не читает, даёт предупреждение «unused `Result` that must be
> used».

### Шаг 2: какая строка, и `?`

Сообщение всё ещё не говорит, **где** ошибка. А `load` отвечает `None` и когда файла нет, и когда в нём плохая строка.
Дайте загрузке собственный тип ошибки и добавьте в начало файла `use std::io;`:

```rust
/// Why the readings could not be loaded.
#[derive(Debug)]
enum AppError {
    Read(io::Error),
    Line(usize, LineError),
}

fn describe(error: &AppError) -> String {
    match error {
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
    }
}
```

Вариант может нести два значения: `Line(usize, LineError)` хранит номер строки и причину. `io::Error` — это ошибка,
которую возвращают файловые операции стандартной библиотеки.

```rust
/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    let mut readings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let reading = parse_line(line).map_err(|error| AppError::Line(index + 1, error))?;
        readings.push(reading);
    }
    Ok(readings)
}

fn load(path: &str) -> Result<Vec<Reading>, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Read)?;
    parse_text(&text)
}
```

Здесь три новинки:

- `enumerate()` выдаёт каждую строку вместе с её позицией: `(0, первая)`, `(1, вторая)`. Люди считают с 1, поэтому
  программа говорит `index + 1`.
- `map_err` меняет ошибку, а `Ok` оставляет как есть. `|error| AppError::Line(index + 1, error)` — это **замыкание**:
  маленькая функция, написанная прямо на месте, с параметрами между вертикальными чертами. Вариант с данными — тоже
  функция, поэтому в `map_err(AppError::Read)` замыкание не нужно.
- `?` после `Result` означает: если это `Ok`, достань значение и работай дальше; если `Err`, сразу верни эту ошибку из
  **этой** функции. Поэтому `load` и `parse_text` сами должны возвращать `Result`.

`main` получает ошибку:

```rust
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let path = &args[0];
    let mut readings = match load(path) {
        Ok(readings) => readings,
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            return;
        }
    };
    if args.len() > 1 && !add_and_save(path, &mut readings, &args[2..]) {
        return;
    }
    report(&readings);
}
```

```bash
cargo run -- damaged.txt
```

```text
error: line 3: `14x0` is not a value
```

```bash
cargo run -- no-such-file.txt
```

```text
error: cannot read the file: No such file or directory (os error 2)
```

(Вторую часть этого сообщения даёт операционная система, поэтому в Windows слова другие.)

### Шаг 3: один тип ошибки на всю программу

`add` отвечает типом `Added`, `add_and_save` — типом `bool`, и каждая печатает свои сообщения. Пусть каждая неудача
будет одним значением, которое доходит до `main`. Замените `AppError` и `describe`:

```rust
/// Everything that can stop the program.
#[derive(Debug)]
enum AppError {
    Usage,
    Read(io::Error),
    Line(usize, LineError),
    Input(LineError),
    WentDown(u32),
    Write(io::Error),
}

fn describe(error: &AppError) -> String {
    match error {
        AppError::Usage => "usage: <file> [add <day> <value> [new]]".to_string(),
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
        AppError::Input(error) => reason(error),
        AppError::WentDown(last) => format!("not added: the last value is already {last}"),
        AppError::Write(cause) => format!("cannot write the file: {cause}"),
    }
}
```

Удалите `enum Added` и замените `add`:

```rust
/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => {
            readings.push(reading);
            Ok(())
        }
    }
}
```

`Result<(), AppError>` означает «возвращать нечего, или ошибка». `()` — пустое значение, а `Ok(())` говорит «сделано».

```rust
fn save(path: &str, readings: &[Reading]) -> Result<(), AppError> {
    fs::write(path, to_text(readings)).map_err(AppError::Write)
}

/// Add the reading that `words` describe and save the file.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> Result<(), AppError> {
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}
```

Посмотрите на `add_and_save`: не удаться могут три вещи, и на каждую хватает одного `?`. Вся работа теперь в `run`, а
`main` только сообщает:

```rust
fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..])?;
    }
    report(&readings);
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(error) = run(&args) {
        eprintln!("error: {}", describe(&error));
    }
}
```

```bash
cargo run -- readings.txt add 2026-05-31 60
```

```text
error: not added: the last value is already 65
```

### Шаг 4: код выхода

Скрипт, который запускает вашу программу, не читает сообщений, он читает код выхода. Берите 2, когда неверно то, что
программе дали (человек должен что-то исправить), и 1, когда подвела система (диск, права доступа). Добавьте в начало
`use std::process::ExitCode;`, а затем:

```rust
/// 2: what the program was given is wrong. 1: the system failed.
fn exit_code(error: &AppError) -> u8 {
    match error {
        AppError::Usage | AppError::Line(..) | AppError::Input(_) | AppError::WentDown(_) => 2,
        AppError::Read(_) | AppError::Write(_) => 1,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            ExitCode::from(exit_code(&error))
        }
    }
}
```

`|` в шаблоне означает «или», а `..` в `Line(..)` — «какие бы значения ни были внутри». `main` может возвращать
значение: здесь это `ExitCode`, который создают как `ExitCode::SUCCESS` или `ExitCode::from(2)`.

```bash
cargo run -- damaged.txt
echo $?
```

```text
error: line 3: `14x0` is not a value
2
```

> Когда на почту приносят посылку с несуществующим индексом, сотрудник не закрывает всё отделение (это была бы паника),
> а возвращает её с ясной причиной: «неверный индекс» — исправить должен клиент (код выхода 2), или «сломались весы» —
> подвела система (код выхода 1). Оператор `?` похож на то, как сотрудник сразу передаёт этот отказ дальше, не пытаясь
> взвешивать коробку без адреса. Где сравнение не работает: человек может отделаться туманными словами, а `Result` с
> собственным `enum` несёт точную причину и заставляет вызывающего на неё посмотреть.

## 4. Сломайте

В `load` уберите `.map_err(AppError::Read)`, чтобы строка стала `let text = fs::read_to_string(path)?;`, и соберите:

```bash
cargo build
```

Первые строки ответа:

```text
error[E0277]: `?` couldn't convert the error to `AppError`
```

`load` обещает `AppError`, а `read_to_string` возвращает ошибку `io::Error`. `?` умеет превратить одну в другую, только
когда кто-то написал, как это делать. Здесь никто не написал, поэтому вы говорите это сами через `map_err`. (Как
написать такое преобразование один раз, рассказывает блок «Ошибки: глубже».) Верните `map_err` на место.

## Предел на то, что вы читаете

`read_to_string` читает всё, что есть. Файл на 20 ГБ или программа, которая без конца пишет в вашу, заберут всю память,
и система завершит вашу программу без всякого сообщения. Входным данным извне нужен предел, даже когда это файл.

`take` обрывает чтение после заданного числа байтов. Просите на один байт больше, чем разрешаете: если он пришёл,
входные данные слишком велики. Без этого лишнего байта обрезанный файл сошёл бы за целый.

```rust
use std::io::{self, Read};

/// Прочитать не больше `limit` байтов. Просим на один больше, чтобы отличить «впритык» от «слишком много».
fn read_limited(source: impl Read, limit: u64) -> Result<String, InputError> {
    let mut bytes = Vec::new();
    source
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(InputError::Read)?;
    if u64::try_from(bytes.len()).is_ok_and(|length| length > limit) {
        return Err(InputError::TooLarge(limit));
    }
    String::from_utf8(bytes).map_err(|_| InputError::NotText)
}
```

`source` — это всё, из чего можно читать: открытый файл или `io::stdin().lock()` (тогда вместо имени файла пишут `-`).
Читаете одну набранную строку через `read_line` — та же беда и то же лекарство: поставьте `take` перед ним. Вся
программа — в [`code/examples/limit.rs`](code/examples/limit.rs):

```bash
cargo run -q -p errors --example limit -- blocks/errors/code/data/readings.txt
head -c 2000000 /dev/zero | cargo run -q -p errors --example limit -- -
```

Вторая команда (Linux и macOS) шлёт два миллиона байтов и получает `error: the input is larger than 1048576 bytes`.

## Короткие правила

- **Ожидаемая неудача** (нет файла, неверные данные) — это `Result`. **Паника**, которая останавливает программу с
  отчётом об аварии, — для ошибок в коде (bugs): для того, чего быть не может. `unwrap()` и `expect("почему")` паникуют
  на `Err`; в тестах это нормально, а в логике программы нет.
- **Полезное сообщение** говорит, что не удалось и с чем именно: строка, слово. Никогда не вставляйте в него пароль или
  целый входной файл, потому что сообщения попадают в журналы.
- **У всего, что приходит извне, есть предел**: у файла и стандартного ввода так же, как у запроса.
- **Обрабатывайте ошибку один раз**: либо верните её, либо сообщите о ней, но не то и другое.

> **По желанию.** Ещё помощники: `ok_or` превращает `Option` в `Result`, `unwrap_or` даёт значение по умолчанию,
> `and_then` присоединяет второй шаг, который тоже может не удаться. `let Ok(value) = ... else { ... };` — это знакомый
> вам `let ... else`, только для `Result`. `?` работает и с `Option` в функции, которая возвращает `Option`. `main`
> может возвращать `Result<(), E>`: тогда ошибка печатается в отладочном виде, а код выхода равен 1.
> `std::process::exit` тоже завершает программу, но пропускает уборку значений, поэтому ещё не записанные данные могут
> пропасть.

## 5. Ваша очередь

Один инструмент для них: `text.split_once(':')` делит текст на первом `:` и даёт `Option<(&str, &str)>`.

Пять задач на другую тему, время суток, в [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p errors -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- Следующий блок — «Первый веб-сервис»: та же программа отвечает по сети.
- По желанию: «Ошибки: глубже» (цепочки причин, `thiserror`, `anyhow`). Откройте его, когда ошибка должна сохранить
  причину для журнала и скрыть её от клиента. Этому блоку нужны «Итераторы и замыкания», поэтому в стандартном курсе он идёт
  после них.
