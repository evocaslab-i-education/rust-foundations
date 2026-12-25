# Помилки: глибше

> **Спочатку потрібно:** [Обробка помилок](../errors/uk.md), [Трейти й типи](../traits/uk.md).

У блоці «Обробка помилок» ваша програма отримала власний `enum` помилок і передавала їх нагору через `?`. Тут помилки
вчаться стандартного трейта `Error`: зберігають причину, перетворюються одна на одну, а шаблонний код пишуть два крейти.
Приклади лежать у [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p errors-deep
cargo test -p errors-deep
```

## `From` і `?`

```rust
fn total(a: &str, b: &str) -> Result<i64, std::num::ParseIntError> {
    Ok(a.parse::<i64>()? + b.parse::<i64>()?)
}
```

Перед поверненням `?` перетворює помилку через `From::from`, тож реалізація `From` дозволяє одній функції зібрати кілька
типів помилок. Коли її немає, буде E0277 («`?` couldn't convert the error»).

## Ще два помічники

`ok_or_else` перетворює `Option` на `Result`, як і `ok_or`, але створює помилку лише тоді, коли значення немає: беріть
його, коли створення чогось коштує, як `format!`. А `collect` уміє зібрати ітератор результатів в один
`Result<Vec<_>, _>`: він зупиняється на першому `Err`.

```rust
fn key(line: &str) -> Result<&str, String> {
    let (key, _) = line.split_once('=').ok_or_else(|| format!("no `=` in {line}"))?;
    Ok(key)
}

fn quantities(text: &str) -> Result<Vec<u32>, QuantityError> {
    text.split_whitespace().map(parse_quantity).collect()
}
```

`QuantityError` та `parse_quantity` узято з прикладів нижче.

## Власний тип помилки

У бібліотеці зазвичай є `enum` з варіантом на кожен спосіб невдачі, щоб код, який викликає, міг зробити `match`. Він реалізує
`Debug`, `Display` та `std::error::Error`.

```rust
#[derive(Debug)]
enum AgeError { NotANumber(ParseIntError), TooBig(u32) }
impl std::fmt::Display for AgeError { /* коротке повідомлення з малої літери, без крапки */ }
impl std::error::Error for AgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { /* причина */ }
}
```

## Ланцюжок причин (cause chain)

`source()` повертає помилку, яка спричинила цю. Добра помилка каже, що сталося на її рівні, а причину лишає
`source`; звіт проходить ланцюжком і друкує «cannot load settings: bad port: the port is empty». Не вставляйте текст
причини ще й у `Display`, інакше він з'явиться двічі.

## `thiserror` і `anyhow`

[`thiserror`](https://docs.rs/thiserror) пише шаблонний код для власних типів:

```rust
#[derive(Debug, thiserror::Error)]
enum QuantityError {
    #[error("the quantity is not a number")]
    NotANumber(#[from] ParseIntError),   // From і причина (source)
    #[error("the quantity must be above zero")]
    Zero,
}
```

Поле з назвою `source` або з `#[source]` чи `#[from]` стає причиною.

[`anyhow`](https://docs.rs/anyhow) є єдиним типом помилки для **застосунків**, які лише повідомляють про помилки.
Будь-який `std::error::Error`, що є `Send + Sync + 'static`, перетворюється на `anyhow::Error` через `?`. Додавайте, що ви робили, через `context`
чи `with_context` (замикання виконується лише при невдачі), виходьте достроково через `bail!` та `ensure!`,
друкуйте з `{:#}` в один рядок або з `{:?}` зі списком причин, а певний тип шукайте через `downcast_ref`.

Поширене правило: бібліотеки повертають типізовану помилку (часто з `thiserror`), бінарні програми беруть `anyhow`.
Бібліотека, що повертає `anyhow::Error`, змушує код, який її викликає, робити downcast.

## Коли панікувати

Паніка призначена для помилок у коді (bugs): порушений інваріант, індекс, який «не може» вийти за межі. Очікувані невдачі, як-от відсутній
файл чи хибні дані — це `Result`. `unwrap()` і `expect("чому це не може не вдатися")` панікують на `Err`; у тестах та
малих прикладах це нормально, а в логіці програми беріть `?`. `Box<dyn Error>` є швидкою заміною `anyhow` без
помічників для контексту.

## Коди виходу

Програма повідомляє про успіх кодом виходу 0. `fn main() -> Result<(), E>` друкує `Err` через `Debug` і завершується
з кодом 1. Паніка в головному потоці дає код 101. Щоб обрати код самому, поверніть `std::process::ExitCode`:

```rust
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");   // помилки йдуть у стандартний потік помилок
            ExitCode::from(2)
        }
    }
}
```

`std::process::exit` теж завершує програму, але не виконує деструктори, тож буферизовані дані можуть загубитися.

## Помилки, які вам трапляться, і що вони означають

- E0277 «`?` couldn't convert the error to ...»: немає `From` з наявної помилки в ту, яку повертає функція. Додайте
  його, скористайтеся `#[from]` або `map_err`.
- E0277 «the `?` operator can only be used in a function that returns `Result` or `Option`»: дайте функції, і `main`
  також, тип результату `Result`.
- Попередження «unused `Result` that must be used»: обробіть результат або напишіть `let _ = ...` і поясніть, чому
  його можна проігнорувати.
- Помилка не переходить в інший потік: `Box<dyn Error>` не є `Send`. Пишіть
  `Box<dyn Error + Send + Sync>`; `anyhow::Error` уже вимагає обох.

## Повідомлення, з якими можна щось зробити

Кажіть, що не вдалося і з чим: файл, ключ, рядок. Не вставляйте в повідомлення паролі, токени чи цілі вхідні файли,
бо повідомлення потрапляють у журнали. Обробляйте помилку один раз: або поверніть її, або повідомте, а не те й інше.

## Вправи

Розв'яжіть сім задач у [`code/src/lib.rs`](code/src/lib.rs): замініть кожен `todo!()`. Потім запустіть:

```bash
cargo test -p errors-deep -- --ignored
```

Застрягли? Є [підказки](hints.uk.md), а наприкінці [самоперевірка](self-check.uk.md).
