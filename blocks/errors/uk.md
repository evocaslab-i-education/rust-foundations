# Обробка помилок

> **Спочатку потрібно:** [Володіння та пам'ять](../ownership/uk.md).

Минулого разу програма навчилася дописувати показник у файл. Тепер хтось відкриває цей файл у редакторі й псує рядок.
Програма має сказати, який це рядок і що з ним не так, а скрипту, який її запустив, повідомити про невдачу.

**Коротко:** у Rust немає винятків. Операція, яка може не вдатися, **повертає** значення: або результат, або помилку.
І компілятор не дає забути на нього глянути.

**Нове тут:** `Result`, оператор `?`, власний `enum` помилок, коди виходу.

## 1. Запустіть

У теці курсу:

```bash
cargo run -p errors -- blocks/errors/code/data/damaged.txt
```

```text
error: line 3: `14x0` is not a value
```

Програма завершилася з **кодом виходу** 2: це число, яке програма лишає по собі, коли закінчується. 0 означає успіх,
усе інше означає невдачу. Побачити його можна одразу після команди: `echo $?` (у PowerShell `echo $LASTEXITCODE`).

## 2. Передбачте

Що надрукує кожна команда і з яким кодом виходу? Запишіть, а тоді запустіть.

```bash
cargo run -p errors -- blocks/errors/code/data/readings.txt
cargo run -p errors -- no-such-file.txt
```

## 3. Зберіть

Далі у своєму пакеті `meterbook`. Повна програма кожного кроку лежить у [`code/examples`](code/examples), а
останнього: [`code/src/main.rs`](code/src/main.rs). Скопіюйте до себе два файли, замінивши старий `readings.txt`:
[`code/data/readings.txt`](code/data/readings.txt) і [`code/data/damaged.txt`](code/data/damaged.txt).

На кожному кроці те, що у вас уже є (функцію чи `enum` з такою самою назвою), треба **замінити**, а нове додати. Те,
чого крок не показує, лишається як було.

### Крок 1: поганий рядок пояснює, що з ним

Досі `parse_line` відповідав `None`: «показника немає». А чому, не казав. `Option` уміє сказати «нічого немає», але для
причини в ньому місця немає. Тип, у якому є місце для причини — це `Result<T, E>`: він є або `Ok(value)` зі значенням
типу `T`, або `Err(error)` з помилкою типу `E`. Ви бачили його в `parse` і `read_to_string`; тепер його повертає ваша
власна функція.

Спершу причини, по варіанту на кожну, і слова для них:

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

`match` по позиченому `&LineError` дає й дані позиченими: `word` має тип `&String`. Тепер `parse_line`:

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

`return Err(...)` одразу виходить із функції з помилкою. Обидва місця, що викликають `parse_line`, тепер мають
розбирати `Result`:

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

> **Якщо забути глянути.** `Result`, який ніхто не читає, дає попередження «unused `Result` that must be used».

### Крок 2: який рядок, і `?`

Повідомлення досі не каже, **де** помилка. А `load` відповідає `None` і тоді, коли файлу немає, і тоді, коли в ньому
поганий рядок. Дайте завантаженню власний тип помилки й додайте вгорі файлу `use std::io;`:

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

Варіант може нести два значення: `Line(usize, LineError)` тримає номер рядка й причину. `io::Error` є помилкою, яку
повертають файлові операції стандартної бібліотеки.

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

Тут три новинки:

- `enumerate()` видає кожен рядок разом з його позицією: `(0, перший)`, `(1, другий)`. Люди рахують з 1, тому програма
  каже `index + 1`.
- `map_err` замінює помилку, а `Ok` лишає як є. `|error| AppError::Line(index + 1, error)` є **замиканням**: маленькою
  функцією, написаною просто на місці, з параметрами між вертикальними рисками. Варіант із даними теж є функцією, тому
  в `map_err(AppError::Read)` замикання не потрібне.
- `?` після `Result` означає: якщо це `Ok`, дістань значення й працюй далі; якщо `Err`, негайно поверни цю помилку з
  **цієї** функції. Тому `load` і `parse_text` самі мають повертати `Result`.

`main` отримує помилку:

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

(Другу частину цього повідомлення дає операційна система, тож у Windows слова інші.)

### Крок 3: один тип помилки на всю програму

`add` відповідає типом `Added`, `add_and_save` типом `bool`, і кожна друкує свої повідомлення. Нехай кожна невдача буде
одним значенням, яке доходить до `main`. Замініть `AppError` і `describe`:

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

Видаліть `enum Added` і замініть `add`:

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

`Result<(), AppError>` означає «повертати нічого, або помилка». `()` є порожнім значенням, а `Ok(())` каже «зроблено».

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

Погляньте на `add_and_save`: не вдатися можуть три речі, і на кожну вистачає одного `?`. Уся робота тепер у `run`, а
`main` лише повідомляє:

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

### Крок 4: код виходу

Скрипт, який запускає вашу програму, не читає повідомлень, він читає код виходу. Беріть 2, коли хибним є те, що
програмі дали (людина має щось виправити), і 1, коли підвела система (диск, права доступу). Додайте вгорі
`use std::process::ExitCode;`, а тоді:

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

`|` у шаблоні означає «або», а `..` у `Line(..)` означає «байдуже, які значення всередині». `main` може повертати
значення: тут `ExitCode`, який створюють як `ExitCode::SUCCESS` або `ExitCode::from(2)`.

```bash
cargo run -- damaged.txt
echo $?
```

```text
error: line 3: `14x0` is not a value
2
```

> Коли на пошті приймають посилку з неіснуючим індексом, оператор не зачиняє відділення на замок (це була б паніка), а
> повертає коробку з чіткою причиною: «неправильний індекс» — виправляти має клієнт (код виходу 2), або «зламалися
> ваги» — підвела система (код виходу 1). Оператор `?` схожий на те, як працівник одразу передає відмову нагору, не
> намагаючись зважувати коробку без адреси. Де порівняння не працює: людина може відбутися нечіткими словами, а
> `Result` з власним `enum` приносить точну причину й змушує того, хто викликав, на неї глянути.

## 4. Зламайте

У `load` приберіть `.map_err(AppError::Read)`, щоб рядок став `let text = fs::read_to_string(path)?;`, і зберіть:

```bash
cargo build
```

Перші рядки відповіді:

```text
error[E0277]: `?` couldn't convert the error to `AppError`
```

`load` обіцяє `AppError`, а `read_to_string` повертає помилку `io::Error`. `?` уміє перетворити одну помилку на іншу лише тоді,
коли хтось написав, як це робити. Тут ніхто не написав, тому ви кажете це самі через `map_err`. (Як написати таке
перетворення один раз, розповідає блок «Помилки: глибше».) Поверніть `map_err` на місце.

## Межа на те, що читаєте

`read_to_string` читає все, що є. Файл на 20 ГБ або програма, яка без кінця пише у вашу, заберуть усю пам'ять, і система
припинить вашу програму без жодного повідомлення. Вхідні дані ззовні потребують межі, навіть коли це файл.

`take` обриває читання після заданої кількості байтів. Просіть на один байт більше, ніж дозволяєте: якщо він прийшов,
вхідні дані завеликі. Без цього зайвого байта обрізаний файл зійшов би за цілий.

```rust
use std::io::{self, Read};

/// Прочитати щонайбільше `limit` байтів. Просимо на один більше, щоб відрізнити «якраз» від «забагато».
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

`source` — це будь-що, з чого можна читати: відкритий файл або `io::stdin().lock()` (тоді замість імені файлу пишуть
`-`). Читаєте один набраний рядок через `read_line` — та сама біда й ті самі ліки: поставте `take` перед ним. Уся
програма — у [`code/examples/limit.rs`](code/examples/limit.rs):

```bash
cargo run -q -p errors --example limit -- blocks/errors/code/data/readings.txt
head -c 2000000 /dev/zero | cargo run -q -p errors --example limit -- -
```

Друга команда (Linux і macOS) шле два мільйони байтів і дістає `error: the input is larger than 1048576 bytes`.

## Короткі правила

- **Очікувана невдача** (немає файлу, хибні дані) — це `Result`. **Паніка**, яка зупиняє програму зі звітом про аварію,
  призначена для помилок у коді (bugs): того, чого статися не може. `unwrap()` і `expect("чому")` панікують на `Err`; у тестах це
  нормально, а в логіці програми ні.
- **Корисне повідомлення** каже, що не вдалося і з чим саме: рядок, слово. Ніколи не вставляйте в нього пароль чи цілий
  вхідний файл, бо повідомлення потрапляють у журнали.
- **Усе, що приходить ззовні, має межу**: файл і стандартний ввід так само, як запит.
- **Обробляйте помилку один раз**: або поверніть її, або повідомте про неї, але не те й інше.

> **За бажанням.** Ще помічники: `ok_or` перетворює `Option` на `Result`, `unwrap_or` дає значення за замовчуванням,
> `and_then` приєднує другий крок, який теж може не вдатися. `let Ok(value) = ... else { ... };` — це знайомий вам
> `let ... else`, тільки для `Result`. `?` працює і з `Option` у функції, що повертає `Option`. `main` може повертати
> `Result<(), E>`: тоді помилка друкується в налагоджувальному вигляді, а код виходу 1. `std::process::exit` теж
> завершує програму, але пропускає прибирання значень, тож ще не записані дані можуть пропасти.

## 5. Ваша черга

Один інструмент для них: `text.split_once(':')` ділить текст на першій `:` і дає `Option<(&str, &str)>`.

П'ять задач на іншу тему, час доби, у [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p errors -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Далі вглиб

- Наступний блок «Перший вебсервіс»: та сама програма відповідає через мережу.
- За бажанням: «Помилки: глибше» (ланцюжки причин, `thiserror`, `anyhow`). Відкрийте, коли помилка має зберегти причину
  для журналу й сховати її від клієнта. Цьому блоку потрібні «Ітератори та замикання», тож у стандартному курсі він іде після
  них.
