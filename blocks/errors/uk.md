# Обробка помилок

> **Спочатку потрібно:** [Тестування та інструменти](../testing/uk.md).

У Rust немає винятків: операція, яка може не вдатися, повертає значення, яке про це каже. Приклади лежать у
[`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p errors
cargo test -p errors
```

## `Result` і `?`

`Result<T, E>` є або `Ok(T)`, або `Err(E)`. Він позначений `#[must_use]`: якщо його проігнорувати, буде
попередження. Оператор `?` дістає значення з `Ok` або одразу повертає помилку з функції.

```rust
fn total(a: &str, b: &str) -> Result<i64, std::num::ParseIntError> {
    Ok(a.parse::<i64>()? + b.parse::<i64>()?)
}
```

Перед поверненням `?` перетворює помилку через `From::from`, тож реалізація `From` дозволяє одній функції зібрати кілька
типів помилок. Коли її немає, буде E0277 («`?` couldn't convert the error»). `?` працює також з `Option` у функції,
що повертає `Option`. Корисні помічники: `map_err`, `ok_or`, `ok_or_else`, `and_then`, `unwrap_or`, `let ... else` та
збирання ітератора результатів у `Result<Vec<_>, _>`.

## Власний тип помилки

У бібліотеці зазвичай є `enum` з варіантом на кожен спосіб невдачі, щоб викликач міг зробити `match`. Він реалізує
`Debug`, `Display` та `std::error::Error`.

```rust
#[derive(Debug)]
enum AgeError { NotANumber(ParseIntError), TooBig(u32) }
impl std::fmt::Display for AgeError { /* коротке повідомлення з малої літери, без крапки */ }
impl std::error::Error for AgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { /* причина */ }
}
```

## Ланцюжок причин (source)

`source()` повертає помилку, яка спричинила цю. Добра помилка каже, що сталося на її рівні, а причину лишає
`source`; звіт проходить ланцюжком і друкує «cannot load settings: bad port: the port is empty». Не вставляйте текст
причини ще й у `Display`, інакше він з'явиться двічі.

## `thiserror` і `anyhow`

[`thiserror`](https://docs.rs/thiserror) пише шаблонний код для власних типів:

```rust
#[derive(Debug, thiserror::Error)]
enum QuantityError {
    #[error("the quantity is not a number")]
    NotANumber(#[from] ParseIntError),   // From і source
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
Бібліотека, що повертає `anyhow::Error`, змушує викликачів робити downcast.

## Коли панікувати

Паніка є для багів: порушений інваріант, індекс, який «не може» вийти за межі. Очікувані невдачі, як-от відсутній
файл чи хибні дані, це `Result`. `unwrap()` і `expect("чому це не може не вдатися")` панікують на `Err`; у тестах та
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
cargo test -p errors -- --ignored
```
