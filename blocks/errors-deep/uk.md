# Помилки: глибше

> **Спочатку потрібно:** [Ітератори та замикання](../iterators/uk.md).

Тепер квартир три, у кожної свій лічильник і свій файл. Один із файлів пошкоджено. «invalid digit found in string», — каже програма.
Правда, але де? У якому файлі, у якому рядку?

**Коротко:** кожна частина програми каже лише те, що не вдалося *в неї самої*, і зберігає помилку, яка це спричинила. Разом виходить
ланцюжок, від файлу аж до цифри.

**Нове тут:** трейт `Error` з методом `source`, `From` і `?`, крейти `thiserror` та `anyhow`, `downcast_ref`.

## 1. Запустіть

```bash
cd blocks/errors-deep/code/data
cargo run -p errors-deep -- flat-1.txt flat-2.txt flat-3.txt
```

```text
flat-1.txt: 3 readings
error: flat-2.txt is damaged: line 2 is wrong: the value is not a number: invalid digit found in string
error: cannot read flat-3.txt: No such file or directory (os error 2)
  is the name right?
```

А тепер відкрийте `flat-2.txt` і знайдіть помилку. Де шукати, ви знаєте, та придивіться уважно.

## 2. Передбачте

Друге повідомлення має чотири частини, розділені двокрапками. Їх написали чотири місця програми, і жодне не знає про решту. Котре з
них знає назву файлу? Котре — номер рядка? І хто каже «invalid digit»?

<details>
<summary>Відповіді</summary>

| Частина | Хто це каже |
| --- | --- |
| `flat-2.txt is damaged` | функція, яка відкриває файл |
| `line 2 is wrong` | прохід по рядках |
| `the value is not a number` | функція, яка читає один рядок |
| `invalid digit found in string` | `parse` зі стандартної бібліотеки |

А помилка ось у чому: останній знак у `35l` — це літера, мала L, а не цифра 1.

</details>

## 3. Зберіть

Створіть невеликий пакет: `cargo new flats`.

### Крок 1: помилка з причиною, вручну

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Why one line is not a reading.
#[derive(Debug)]
enum ReadingError {
    TwoWords,
    Value(ParseIntError),
}

impl fmt::Display for ReadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadingError::TwoWords => f.write_str("a day and a value are needed"),
            ReadingError::Value(_) => f.write_str("the value is not a number"),
        }
    }
}

impl Error for ReadingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ReadingError::TwoWords => None,
            ReadingError::Value(cause) => Some(cause),
        }
    }
}
```

- **`Display` — це повідомлення для людей.** Одне коротке речення з малої літери й без крапки, бо воно може опинитися посеред
  ланцюжка.
- **`Error` робить із типу помилку, з якою вміють працювати інші.** Він вимагає `Debug` і `Display`. Його метод `source` віддає причину,
  якщо вона є. `dyn Error` ви знаєте з трейтів: якийсь тип, що вміє все, що обіцяє `Error`.
- Повідомлення `Value` про причину не згадує. Хто друкує ланцюжок, візьме її з `source`.

### Крок 2: `?` уміє перетворювати

```rust
impl From<ParseIntError> for ReadingError {
    fn from(cause: ParseIntError) -> ReadingError {
        ReadingError::Value(cause)
    }
}

/// The value of a line such as `2026-01-04 1200`.
fn read_value(line: &str) -> Result<u32, ReadingError> {
    let (_day, value) = line.split_once(' ').ok_or(ReadingError::TwoWords)?;
    let value = value.parse::<u32>()?;
    Ok(value)
}
```

`?` ви знаєте: на `Err` він виходить із функції. Але він робить ще одне: викликає для помилки `From::from`. `parse` повертає
`ParseIntError`, функція обіцяє `ReadingError`, а ваш `From` веде від одного до другого. Без нього довелося б писати
`.map_err(ReadingError::Value)?`, як ви робили досі.

```bash
cargo run -p errors-deep --example step1
```

```text
1200
a day and a value are needed
the value is not a number
  because: invalid digit found in string
```

### Крок 3: нехай це пише крейт

Тридцять рядків на два випадки, і вигляд у них завжди той самий. Для цього є `thiserror`:

```bash
cargo add thiserror@2.0.21
```

```rust
/// Why one line is not a reading.
#[derive(Debug, thiserror::Error)]
enum ReadingError {
    #[error("a day and a value are needed")]
    TwoWords,
    #[error("the value is not a number")]
    Value(#[from] ParseIntError),
}
```

Це той самий тип, що й раніше. З `#[error("...")]` виходить `Display`, а з `#[from]` — одразу і `From`, і `source`.

Наступний рівень додає те, що знає лише він, — номер рядка:

```rust
/// Which line is not a reading.
#[derive(Debug, thiserror::Error)]
#[error("line {line} is wrong")]
struct LineError {
    line: usize,
    source: ReadingError,
}
```

Поле з назвою `source` стає причиною без жодного атрибута. `#[from]` тут не підійшов би: сам `ReadingError` номера рядка не знає, тож
ніхто не зробить із нього `LineError` автоматично. Для цього є `map_err`:

```rust
/// All values of a text.
fn read_values(text: &str) -> Result<Vec<u32>, LineError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| {
            read_value(line).map_err(|source| LineError {
                line: index + 1,
                source,
            })
        })
        .collect()
}
```

`collect` робить із багатьох `Result` один. На першому `Err` він зупиняється.

### Крок 4: `anyhow` для програми

`check` може не впоратися двома способами: з `io::Error` і з `LineError`. Можна було б написати третій enum. Але тут ніхто не питає, який
це випадок, помилку лише показують. Для цього є `anyhow`:

```bash
cargo add anyhow@1.0.105
```

```rust
use anyhow::Context;

fn check(path: &str) -> anyhow::Result<usize> {
    let text = fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    let values = read_values(&text).with_context(|| format!("{path} is damaged"))?;
    Ok(values.len())
}
```

- `anyhow::Error` приймає будь-яку помилку, яка реалізує `Error` і може перейти в інший потік. `anyhow::Result<usize>` — це коротко
  `Result<usize, anyhow::Error>`.
- `with_context` додає нову ланку на початок ланцюжка. Замикання працює, лише коли щось не вдалося.

```rust
/// 2: a file is damaged. 1: the system failed.
fn code_for(error: &anyhow::Error) -> u8 {
    if error.downcast_ref::<LineError>().is_some() {
        2
    } else {
        1
    }
}

fn main() -> ExitCode {
    let mut worst = 0;
    for path in env::args().skip(1) {
        match check(&path) {
            Ok(count) => println!("{path}: {count} readings"),
            Err(error) => {
                eprintln!("error: {error:#}");
                if let Some(cause) = error.downcast_ref::<io::Error>()
                    && cause.kind() == io::ErrorKind::NotFound
                {
                    eprintln!("  is the name right?");
                }
                worst = worst.max(code_for(&error));
            }
        }
    }
    ExitCode::from(worst)
}
```

`{error}` друкує лише верхнє повідомлення, `{error:#}` — весь ланцюжок. `downcast_ref` шукає в ньому певний тип, і доданий зверху
контекст йому не заважає. Тож програма й далі відрізняє пошкоджені дані (2) від збою системи (1).

[Хто додає яку частину повідомлення](pictures.yaml#chain)

**Що коли брати?** Якщо той, хто викликає, може захотіти зробити `match`, повертайте власний enum, за бажання з `thiserror`. Так є майже
в кожній бібліотеці. Якщо помилку лише покажуть, як у `main` і поруч із ним, беріть `anyhow`.

> Посилка не приїхала. Магазин каже: «доставка не вдалася». Диспетчерська каже: «машина не дісталася вулиці». Водій каже: «дорогу
> перекрито». Кожен розповідає лише своє, а разом зрозуміло, що робити. Де порівняння не працює: люди переказують і дорогою щось
> змінюють. А `source` передає саму початкову помилку, тож програма ще може подивитися на її тип.

## 4. Зламайте

**Скажіть причину двічі.** Змініть повідомлення на `#[error("the value is not a number: {0}")]`:

```text
error: flat-2.txt is damaged: line 2 is wrong: the value is not a number: invalid digit found in string: invalid digit found in string
```

Місце причини або в повідомленні, або в `source`, але ніколи не в обох.

**Забудьте дорогу.** Приберіть `#[from]`:

```text
error[E0277]: `?` couldn't convert the error to `ReadingError`
...
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

Компілятор шукав `From` і не знайшов. Виходів два: `#[from]` або `map_err` саме в цьому місці.

**Покажіть замало.** У `main` напишіть `{error}` замість `{error:#}`:

```text
error: flat-2.txt is damaged
```

Усе на місці, тільки ніхто цього не бачить. Якщо повідомлення колись скаже вам замало, спершу подивіться, як його друкують.

## Короткі правила

- Кожен рівень каже, що не вдалося *в нього* і з чим: файл, рядок, ключ.
- Причина йде в `source`, а не ще й у повідомлення.
- Власний enum там, де той, хто викликає, вирішує; `anyhow` там, де помилку лише показують.
- Помилку або передають далі, або повідомляють. Хто робить і те, і те, той пише в журнал одне й те саме двічі.
- Жодних паролів і цілих файлів у повідомленнях: вони потрапляють у журнали.
- `Result` — для того, що може статися (немає файлу, хибні дані), паніка — для того, чого статися не мало (помилка в самій програмі).

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): прочитати порт, віддати його причину, додати числа з рядків, надрукувати ланцюжок,
прочитати налаштування, додати до них контекст і вибрати код виходу.

```bash
cargo test -p errors-deep -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- `fn main() -> anyhow::Result<()>` теж працює. Тоді помилку буде надруковано з усіма причинами одна під одною, а код виходу буде 1.
  Паніка дає 101.
- `ok_or_else(|| ...)` — це `ok_or` для помилок, створення яких чогось коштує, наприклад із `format!`.
- `bail!("...")` виходить із функції з помилкою `anyhow`, `ensure!(умова, "...")` робить це, якщо умова не справджується.
- `Box<dyn Error>` теж уміщає будь-яку помилку, без крейта, але й без `context`. Для потоків пишіть `Box<dyn Error + Send + Sync>`.
- `std::process::exit` завершує програму одразу, нічого не прибравши. Краще повертайте з `main` значення `ExitCode`.
