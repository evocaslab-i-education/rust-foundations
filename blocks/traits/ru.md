# Трейты и типы

> **Сначала нужно:** Обработка ошибок.

До сих пор программа считала единицы. Но счёт приходит в деньгах, и поставщик предлагает две цены: одна одинакова для
каждой единицы, другая сначала низкая, а после порога растёт. Какая выгоднее именно вам?

**Коротко:** **трейт** (trait) — это перечень того, что тип умеет. Код, который просит только трейт, работает с каждым
типом, у которого он есть, в том числе и с тем, который вы напишете через год.

**Новое здесь:** методы и `impl`, модули (`mod`, `pub`), `trait`, обобщённые функции, `Box<dyn Trait>`, собственный
`Display`.

## 1. Запустите

В папке курса:

```bash
cargo run -p traits -- blocks/traits/code/data/readings.txt cost 26 20/100/35
```

```text
26 for each unit: 91.00
20 up to 100 units, then 35: 83.50
cheapest: 20 up to 100 units, then 35
```

Цена записывается одним словом. `26` — это 26 копеек за каждую единицу. `20/100/35` — это 20 копеек за каждую из первых
100 единиц периода и 35 копеек за каждую следующую.

## 2. Предскажите

За три периода из файла израсходовано 140, 150 и 60 единиц. Теперь верхняя часть второй цены становится 60 копеек. Какая
цена победит и сколько выйдет по второй? Посчитайте на бумаге, а потом запустите.

```bash
cargo run -p traits -- blocks/traits/code/data/readings.txt cost 26 20/100/60
```

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Полная программа каждого шага лежит в [`code/examples`](code/examples), а
последнего — в [`code/src`](code/src/main.rs). Они вырастают из программы блока «Обработка ошибок». Если с тех пор в
вашей появился веб-сервер, оставьте его: изменения подойдут и там. Скопируйте [`readings.txt`](code/data/readings.txt)
поверх старого.

Как и раньше, то, что у вас уже есть, нужно **заменить**, а новое — добавить.

### Шаг 1: структура, которая что-то умеет

`main.rs` становится длинным, поэтому цены переезжают в отдельный файл. Создайте `src/price.rs`:

```rust
//! What the used units cost.

/// The same price for every unit, in cents.
pub struct Flat {
    pub cents: u32,
}

impl Flat {
    pub fn cost(&self, units: u32) -> u64 {
        u64::from(self.cents) * u64::from(units)
    }
}
```

- `impl Flat { ... }` содержит функции, которые принадлежат `Flat`. Если первый параметр функции — `self`, это
  **метод**: его вызывают через точку, `price.cost(140)`, и `self` — это значение перед точкой.
- `&self` заимствует это значение, точно так же как `&` в любом другом параметре. С `&mut self` метод мог бы его
  изменить, а просто `self` забрал бы его у вызывающего.
- `u64::from` превращает `u32` в `u64`. Большая цена, умноженная на много единиц, в `u32` может не поместиться.

Файл — это **модуль**. В начале `main.rs` скажите программе, что он есть, и возьмите из него имя:

```rust
mod price;

use price::Flat;
```

Всё в модуле приватно: `main.rs` видит только то, что помечено `pub`, причём отдельно для структуры, для каждого поля и
для каждого метода.

Цена, которую не удалось прочитать, — ещё одна неудача. Добавьте в `AppError` вариант `Price(String)`, в `match` функции
`describe` — строку, а в `match` функции `exit_code` — ещё один шаблон:

```rust
        AppError::Price(word) => format!("`{word}` is not a price"),
```

```rust
        | AppError::Price(_) => 2,
```

Теперь сама команда. Добавьте функцию:

```rust
fn show_cost(path: &str, words: &[String]) -> Result<(), AppError> {
    let readings = load(path)?;
    let Ok(cents) = words[0].parse::<u32>() else {
        return Err(AppError::Price(words[0].clone()));
    };
    let price = Flat { cents };
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            println!("{}: {units} units cost {}", pair[1].day, price.cost(units));
        }
    }
    Ok(())
}
```

и сделайте эти строки первыми в `run`:

```rust
    if args.len() > 2 && args[1] == "cost" {
        return show_cost(&args[0], &args[2..]);
    }
```

В тексте об использовании (usage) тоже упомяните `cost <price>...`.

```bash
cargo run -- readings.txt cost 26
```

```text
2026-02-28: 140 units cost 3640
2026-03-31: 150 units cost 3900
2026-04-30: 60 units cost 1560
```

Суммы пока в копейках. На деньги они станут похожи на шаге 4.

### Шаг 2: вторая цена и что у них общего

Цена со ступенями — это другой тип с другими полями. Но программе от обоих нужно одно и то же: «сколько стоят эти
единицы?» и «как тебя назвать?». Запишите это как трейт. В `price.rs` поставьте над `Flat`:

```rust
/// A way to count what the units of one period cost.
pub trait Price {
    fn cost(&self, units: u32) -> u64;

    fn label(&self) -> String;

    /// One line of the report. Every price gets this method without writing it.
    fn line(&self, units: u32) -> String {
        format!("{units} units cost {}", self.cost(units))
    }
}
```

`cost` и `label` заканчиваются точкой с запятой: каждый тип должен принести свои. У `line` есть тело, то есть реализация
**по умолчанию**: тип получает её даром, но может написать и собственную.

Замените `impl Flat` и добавьте вторую цену:

```rust
impl Price for Flat {
    fn cost(&self, units: u32) -> u64 {
        u64::from(self.cents) * u64::from(units)
    }

    fn label(&self) -> String {
        format!("{} for each unit", self.cents)
    }
}

/// One price for the first `limit` units of a period and another for the rest, in cents.
pub struct Steps {
    pub low: u32,
    pub limit: u32,
    pub high: u32,
}

impl Price for Steps {
    fn cost(&self, units: u32) -> u64 {
        let cheap = units.min(self.limit);
        let rest = units - cheap;
        u64::from(self.low) * u64::from(cheap) + u64::from(self.high) * u64::from(rest)
    }

    fn label(&self) -> String {
        format!(
            "{} up to {} units, then {}",
            self.low, self.limit, self.high
        )
    }
}
```

`impl Price for Flat` читается так: «`Flat` умеет то, чего просит `Price`». Собственного `pub` у методов уже нет: они
видны там же, где виден трейт. `units.min(self.limit)` — это меньшее из двух чисел.

В `main.rs` напишите `use price::{Flat, Price, Steps};`. Трейт тоже нужно назвать: без этого компилятор не видит его
методов. Затем замените `show_cost`:

```rust
fn print_cost<P: Price>(readings: &[Reading], price: &P) {
    println!("{}", price.label());
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            println!("{}: {}", pair[1].day, price.line(units));
        }
    }
}

/// Read a whole number of cents, or units, that is a part of the price `word`.
fn parse_number(text: &str, word: &str) -> Result<u32, AppError> {
    text.parse::<u32>()
        .map_err(|_| AppError::Price(word.to_string()))
}

fn show_cost(path: &str, words: &[String]) -> Result<(), AppError> {
    let readings = load(path)?;
    let word = &words[0];
    let parts: Vec<&str> = word.split('/').collect();
    if parts.len() == 1 {
        let price = Flat {
            cents: parse_number(parts[0], word)?,
        };
        print_cost(&readings, &price);
    } else if parts.len() == 3 {
        let price = Steps {
            low: parse_number(parts[0], word)?,
            limit: parse_number(parts[1], word)?,
            high: parse_number(parts[2], word)?,
        };
        print_cost(&readings, &price);
    } else {
        return Err(AppError::Price(word.clone()));
    }
    Ok(())
}
```

`print_cost` — **обобщённая** (generic) функция. `<P: Price>` читайте как «для любого типа `P`, у которого есть трейт
`Price`». Часть после двоеточия — это **ограничение** (bound), и оно действует в обе стороны: передать можно только тип
с этим трейтом, а сама функция может делать с `price` только то, что трейт перечисляет. Такие же скобки вы уже видели с
другой стороны: `Vec<Reading>` — это обобщённый `Vec`, в который подставили один тип.

```bash
cargo run -- readings.txt cost 20/100/35
```

```text
20 up to 100 units, then 35
2026-02-28: 140 units cost 3400
2026-03-31: 150 units cost 3750
2026-04-30: 60 units cost 1200
```

### Шаг 3: несколько цен в одном списке

Посмотрите на `show_cost`: `print_cost(&readings, &price)` стоит там дважды. Хочется написать
`let price = if parts.len() == 1 { Flat { ... } } else { Steps { ... } };` и вызвать функцию один раз. Компилятор
отказывает:

```text
error[E0308]: `if` and `else` have incompatible types
```

У переменной один тип, а `Flat` и `Steps` — это два, да ещё и разного размера в памяти. У `Vec` правило то же, а чтобы
сравнивать цены, нам нужен их список. Выход — положить каждую цену в коробку и сказать только, что она умеет:

```rust
/// `26` is a flat price, `20/100/35` is a price in steps.
fn parse_price(word: &str) -> Result<Box<dyn Price>, AppError> {
    let parts: Vec<&str> = word.split('/').collect();
    if parts.len() == 1 {
        return Ok(Box::new(Flat {
            cents: parse_number(parts[0], word)?,
        }));
    }
    if parts.len() == 3 {
        return Ok(Box::new(Steps {
            low: parse_number(parts[0], word)?,
            limit: parse_number(parts[1], word)?,
            high: parse_number(parts[2], word)?,
        }));
    }
    Err(AppError::Price(word.to_string()))
}
```

`Box::new(value)` кладёт значение в кучу (heap) и хранит указатель на него. Все указатели одного вида имеют одинаковый
размер, поэтому `Box<dyn Price>` — это **один** тип, что бы ни лежало внутри. `dyn Price` означает «какой-то тип с
трейтом `Price`; какой именно, выяснится, когда программа будет работать».

Теперь остальное: сумма по одной цене, строки для одной цены и сравнение.

```rust
fn total(readings: &[Reading], price: &dyn Price) -> u64 {
    let mut cents = 0;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            cents += price.cost(units);
        }
    }
    cents
}

fn print_cost(readings: &[Reading], price: &dyn Price) {
    println!("{}", price.label());
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            println!("{}: {}", pair[1].day, price.line(units));
        }
    }
    println!("total: {}", total(readings, price));
}

/// One price: a line for each period. Several prices: the total of each and the cheapest.
fn show_cost(path: &str, words: &[String]) -> Result<(), AppError> {
    let readings = load(path)?;
    let mut prices = Vec::new();
    for word in words {
        prices.push(parse_price(word)?);
    }
    if prices.len() == 1 {
        print_cost(&readings, prices[0].as_ref());
        return Ok(());
    }
    let mut best: Option<(u64, String)> = None;
    for price in &prices {
        let money = total(&readings, price.as_ref());
        println!("{}: {money}", price.label());
        let is_cheaper = match &best {
            Some((least, _)) => money < *least,
            None => true,
        };
        if is_cheaper {
            best = Some((money, price.label()));
        }
    }
    if let Some((_, label)) = best {
        println!("cheapest: {label}");
    }
    Ok(())
}
```

`price.as_ref()` заимствует то, что лежит в коробке, и даёт `&dyn Price`. `(u64, String)` — это **кортеж** (tuple): два
значения, которые ходят вместе. `least` заимствовано, поэтому `*least` берёт для сравнения само число.

```bash
cargo run -- readings.txt cost 26 20/100/35
```

```text
26 for each unit: 9100
20 up to 100 units, then 35: 8350
cheapest: 20 up to 100 units, then 35
```

### Шаг 4: деньги, похожие на деньги

`8350` легко прочитать неправильно, и ничто не мешает прибавить копейки к единицам: и то и другое — числа. Дайте деньгам
собственный тип. В `price.rs` добавьте в начало `use std::fmt;`, а затем:

```rust
/// An amount of money in cents, shown as `36.40`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u64);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}
```

- `struct Money(pub u64)` — это структура, у поля которой нет имени, только номер `0`: `money.0`.
- `{}` в `println!` — тоже трейт: `Display` из стандартной библиотеки. Напишите `fmt` один раз, и `Money` заработает в
  `println!` и `format!` и получит `to_string()`. `write!` — это `format!`, который пишет в `f`, а `{:02}` означает «не
  меньше двух цифр, с нулём впереди».
- `#[derive(...)]` просит компилятор написать трейты за вас: `PartialEq` даёт `==`, `PartialOrd` даёт `<`, `Debug` даёт
  `{:?}`, а `Copy` позволяет копировать маленькое значение вместо перемещения.

Пусть `cost` возвращает `Money`: в трейте и в обоих типах. Тела становятся такими:

```rust
        Money(u64::from(self.cents) * u64::from(units))
```

```rust
        Money(u64::from(self.low) * u64::from(cheap) + u64::from(self.high) * u64::from(rest))
```

Теперь соберите, и пусть компилятор проведёт вас по `main.rs`: он назовёт каждое место, где деньги всё ещё считаются
просто числом. Их немного: `use price::{Flat, Money, Price, Steps};`, затем `total` возвращает `Money` (складывайте
`price.cost(units).0`, а в конце верните `Money(cents)`), а `best` становится `Option<(Money, String)>`. Строка
`money < *least` остаётся как была, потому что у `Money` есть `PartialOrd`.

```bash
cargo run -- readings.txt cost 20/100/35
```

```text
20 up to 100 units, then 35
2026-02-28: 140 units cost 34.00
2026-03-31: 150 units cost 37.50
2026-04-30: 60 units cost 12.00
total: 83.50
```

## 4. Сломайте

В `price.rs` удалите из `impl Price for Flat` весь метод `label` и соберите:

```bash
cargo build
```

```text
error[E0046]: not all trait items implemented, missing: `label`
```

А с `line` случилось бы то же самое? Нет: у него есть тело по умолчанию. Верните `label`.

Затем в `total` замените `price: &dyn Price` на `price: dyn Price`. Чего не хватает самому `dyn Price`, но есть у
указателя на него? Прочитайте первую строку ошибки и верните `&`.

## Обобщения или `dyn`

[Два способа вызвать метод трейта](pictures.yaml#dispatch)

- **Обобщение**, `fn f<P: Price>(price: &P)`: компилятор пишет отдельную копию функции для каждого типа, с которым вы её
  вызываете. Это быстро, и это обычный выбор, когда в каждом вызове тип один.
- **`dyn`**, `&dyn Price` или `Box<dyn Price>`: копия функции одна, а нужный метод программа находит в таблице уже во
  время работы. Берите его, когда разные типы лежат в одном списке или когда тип становится известен только из входных
  данных, как здесь.

> Розетке всё равно, что в неё включают — чайник, лампу или зарядку: ей важно только, чтобы вилка имела нужную форму.
> Эта форма и есть трейт. Розетка, сделанная под один прибор, похожа на обобщённую функцию, в которую подставили один
> тип, а удлинитель, куда рядом включили и лампу, и зарядку, — на `Vec<Box<dyn Trait>>`. Где сравнение не работает: в
> настоящую розетку можно воткнуть кривой переходник и выбить автомат, а Rust проверяет каждую вилку ещё до запуска
> программы.

## Короткие правила

- Начинайте с обычной структуры с методами. Трейт пишите тогда, когда так же нужно обращаться со **вторым** типом.
- Просите только те трейты, которыми пользуетесь: `T: PartialOrd`, если сравниваете, `T: Display`, если печатаете.
- Число со смыслом (деньги, метры, идентификатор) заслуживает собственного типа.
- То, что компилятор может написать сам, берите через `derive`. `Display` пишите сами: только вы знаете, что должен
  увидеть человек.

## 5. Ваша очередь

Два инструмента для них. `Self` внутри `impl` — это сам тип, а функцию без `self` вызывают через `::`, например
`Parcel::cube(15, 700)`; одну такую вы уже знаете: `Vec::new()`. А `a.div_ceil(b)` делит и округляет вверх:
`7_u32.div_ceil(3)` равно 3.

Семь задач о посылках и тех, кто их возит, в [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p traits -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

Следующий блок стандартного курса — «Итераторы и замыкания»: что умеет `|pair|` и сколько единиц ушло за каждый месяц.

По желанию: «Трейты: глубже» (`+` для собственного типа, сортировка по своему правилу, какие трейты работают как `dyn`,
`Send` и `Sync`). Откройте его, когда компилятор скажет, что трейт не «dyn compatible» или что тип не `Sized`.
