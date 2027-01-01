# Ошибки: глубже

> **Сначала нужно:** Итераторы и замыкания.

Теперь квартир три, у каждой свой счётчик и свой файл. Один из файлов повреждён. «invalid digit found in string», —
говорит программа. Верно, но где? В каком файле, в какой строке?

**Коротко:** каждая часть программы говорит только о том, что не удалось *у неё самой*, и хранит ошибку, из-за которой
это случилось. Вместе получается цепочка, от файла до самой цифры.

**Новое здесь:** трейт `Error` с методом `source`, `From` и `?`, крейты `thiserror` и `anyhow`, `downcast_ref`.

## 1. Запустите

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

А теперь откройте `flat-2.txt` и найдите ошибку. Где искать, вы знаете, но смотрите внимательно.

## 2. Предскажите

Во втором сообщении четыре части, разделённые двоеточиями. Их написали четыре места программы, и ни одно не знает про
остальные три. Какое из них знает имя файла? Какое — номер строки? И кто говорит «invalid digit»?

<details>
<summary>Ответы</summary>

| Часть | Кто это говорит |
| --- | --- |
| `flat-2.txt is damaged` | функция, которая открывает файл |
| `line 2 is wrong` | проход по строкам |
| `the value is not a number` | функция, которая читает одну строку |
| `invalid digit found in string` | `parse` из стандартной библиотеки |

А ошибка вот какая: последний знак в `35l` — это буква, маленькая L, а не цифра 1.

</details>

## 3. Соберите

Создайте небольшой пакет: `cargo new flats`.

### Шаг 1: ошибка с причиной, вручную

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

- **`Display` — это сообщение для людей.** Одно короткое предложение с маленькой буквы и без точки, потому что оно может
  оказаться посреди цепочки.
- **`Error` делает из типа ошибку, с которой умеют работать другие.** Он требует `Debug` и `Display`. Его метод `source`
  отдаёт причину, если она есть. `dyn Error` знаком вам по трейтам: какой-то тип, который умеет всё, что обещает
  `Error`.
- Сообщение `Value` о причине не упоминает. Кто печатает цепочку, возьмёт её из `source`.

### Шаг 2: `?` умеет преобразовывать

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

`?` вы знаете: на `Err` он выходит из функции. Но он делает ещё кое-что: вызывает для ошибки `From::from`. `parse`
возвращает `ParseIntError`, функция обещает `ReadingError`, а ваш `From` ведёт от одного к другому. Без него пришлось бы
писать `.map_err(ReadingError::Value)?`, как вы делали раньше.

```bash
cargo run -p errors-deep --example step1
```

```text
1200
a day and a value are needed
the value is not a number
  because: invalid digit found in string
```

### Шаг 3: пусть это пишет крейт

Тридцать строк на два случая, и выглядят они всегда одинаково. Для этого есть `thiserror`:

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

Это тот же тип, что и раньше. Из `#[error("...")]` получается `Display`, а из `#[from]` — сразу и `From`, и `source`.

Следующий уровень добавляет то, что знает только он, — номер строки:

```rust
/// Which line is not a reading.
#[derive(Debug, thiserror::Error)]
#[error("line {line} is wrong")]
struct LineError {
    line: usize,
    source: ReadingError,
}
```

Поле с именем `source` становится причиной без всяких атрибутов. `#[from]` здесь не подошёл бы: сам `ReadingError`
номера строки не знает, поэтому никто не сделает из него `LineError` автоматически. Для этого есть `map_err`:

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

`collect` делает из многих `Result` один. На первом же `Err` он останавливается.

### Шаг 4: `anyhow` для программы

`check` может не справиться двумя способами: с `io::Error` и с `LineError`. Можно было бы написать третий enum. Но здесь
никто не спрашивает, какой это случай, ошибку только показывают. Для этого есть `anyhow`:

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

- `anyhow::Error` принимает любую ошибку, которая реализует `Error` и может перейти в другой поток.
  `anyhow::Result<usize>` — это короткая запись для `Result<usize, anyhow::Error>`.
- `with_context` добавляет новое звено в начало цепочки. Замыкание выполняется, только если что-то не удалось.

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

`{error}` печатает только верхнее сообщение, `{error:#}` — всю цепочку. `downcast_ref` ищет в ней определённый тип, и
добавленный сверху контекст ему не мешает. Поэтому программа по-прежнему отличает повреждённые данные (2) от сбоя
системы (1).

[Кто добавляет какую часть сообщения](pictures.yaml#chain)

**Что когда брать?** Если вызывающий может захотеть сделать `match`, возвращайте собственный enum, при желании с
`thiserror`. Так сделано почти в каждой библиотеке. Если ошибку только покажут, как в `main` и рядом с ней, берите
`anyhow`.

> Посылка не пришла. Магазин говорит: «доставка не удалась». Диспетчер говорит: «машина не доехала до улицы». Водитель
> говорит: «дорога перекрыта». Каждый рассказывает только своё, а вместе понятно, что делать. Где сравнение не работает:
> люди пересказывают и по дороге что-то меняют. А `source` передаёт саму исходную ошибку, поэтому программа всё ещё
> может посмотреть на её тип.

## 4. Сломайте

**Назовите причину дважды.** Измените сообщение на `#[error("the value is not a number: {0}")]`:

```text
error: flat-2.txt is damaged: line 2 is wrong: the value is not a number: invalid digit found in string: invalid digit found in string
```

Место причины либо в сообщении, либо в `source`, но никогда не в обоих.

**Забудьте дорогу.** Уберите `#[from]`:

```text
error[E0277]: `?` couldn't convert the error to `ReadingError`
...
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

Компилятор искал `From` и не нашёл. Выхода два: `#[from]` или `map_err` именно в этом месте.

**Покажите слишком мало.** В `main` напишите `{error}` вместо `{error:#}`:

```text
error: flat-2.txt is damaged
```

Всё по-прежнему на месте, только никто этого не видит. Если сообщение когда-нибудь скажет вам слишком мало, сначала
посмотрите, как его печатают.

## Короткие правила

- Каждый уровень говорит, что не удалось *у него* и с чем: файл, строка, ключ.
- Причина идёт в `source`, а не ещё и в сообщение.
- Собственный enum там, где вызывающий принимает решение; `anyhow` там, где ошибку только показывают.
- Ошибку либо передают дальше, либо о ней сообщают. Кто делает и то и другое, пишет в журнал одно и то же дважды.
- Никаких паролей и целых файлов в сообщениях: они попадают в журналы.
- `Result` — для того, что может случиться (нет файла, неверный ввод), паника — для того, чего случиться не должно
  (ошибка в самой программе).

## 5. Ваша очередь

Семь задач в [`code/src/lib.rs`](code/src/lib.rs): прочитать порт, отдать его причину, сложить числа из строк,
напечатать цепочку, прочитать настройки, добавить к ним контекст и выбрать код выхода.

```bash
cargo test -p errors-deep -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- `fn main() -> anyhow::Result<()>` тоже работает. Тогда ошибка печатается со всеми причинами, одна под другой, а код
  выхода будет 1. Паника даёт 101.
- `ok_or_else(|| ...)` — это `ok_or` для ошибок, создание которых чего-то стоит, например с `format!`.
- `bail!("...")` выходит из функции с ошибкой `anyhow`, `ensure!(условие, "...")` делает это, если условие не выполнено.
- `Box<dyn Error>` тоже вмещает любую ошибку, без крейта, но и без `context`. Для потоков пишите
  `Box<dyn Error + Send + Sync>`.
- `std::process::exit` завершает программу сразу, ничего за собой не прибрав. Лучше возвращайте из `main` значение
  `ExitCode`.
