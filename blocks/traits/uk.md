# Трейти й типи

> **Спочатку потрібно:** [Обробка помилок](../errors/uk.md).

Досі програма рахувала одиниці. Але рахунок приходить у грошах, і постачальник пропонує дві ціни: одна однакова для
кожної одиниці, інша спершу низька, а після межі зростає. Яка вигідніша саме вам?

**Коротко:** **трейт** (trait) — це перелік того, що тип уміє. Код, який просить лише трейт, працює з кожним типом, що
його має, зокрема й з тим, який ви напишете за рік.

**Нове тут:** методи та `impl`, модулі (`mod`, `pub`), `trait`, узагальнені функції, `Box<dyn Trait>`, власний
`Display`.

## 1. Запустіть

У теці курсу:

```bash
cargo run -p traits -- blocks/traits/code/data/readings.txt cost 26 20/100/35
```

```text
26 for each unit: 91.00
20 up to 100 units, then 35: 83.50
cheapest: 20 up to 100 units, then 35
```

Ціна записується одним словом. `26` — це 26 копійок за кожну одиницю. `20/100/35` — це 20 копійок за кожну з перших 100
одиниць періоду і 35 копійок за кожну наступну.

## 2. Передбачте

За три періоди з файлу витрачено 140, 150 і 60 одиниць. Тепер верхня частина другої ціни стає 60 копійок. Яка ціна
переможе і скільки вийде за другою? Порахуйте на папері, а тоді запустіть.

```bash
cargo run -p traits -- blocks/traits/code/data/readings.txt cost 26 20/100/60
```

## 3. Зберіть

Далі у своєму пакеті `meterbook`. Повна програма кожного кроку лежить у [`code/examples`](code/examples), а останнього:
у [`code/src`](code/src/main.rs). Вони виростають із програми блоку «Обробка помилок». Якщо відтоді у вашій з'явився
вебсервер, лишіть його: зміни підійдуть і там. Скопіюйте [`readings.txt`](code/data/readings.txt) поверх старого.

Як і раніше, те, що у вас уже є, треба **замінити**, а нове додати.

### Крок 1: структура, яка щось уміє

`main.rs` стає задовгим, тож ціни переїжджають в окремий файл. Створіть `src/price.rs`:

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

- `impl Flat { ... }` містить функції, які належать `Flat`. Якщо перший параметр функції — `self`, це **метод**: його
  викликають через крапку, `price.cost(140)`, і `self` — це значення перед крапкою.
- `&self` позичає це значення, так само як `&` у будь-якому іншому параметрі. З `&mut self` метод міг би його змінити, а
  просто `self` забрав би його у того, хто викликав.
- `u64::from` перетворює `u32` на `u64`. Велика ціна, помножена на багато одиниць, у `u32` може не вміститися.

Файл — це **модуль**. Угорі `main.rs` скажіть програмі, що він є, і візьміть із нього назву:

```rust
mod price;

use price::Flat;
```

Усе в модулі приватне: `main.rs` бачить лише позначене `pub`, причому окремо для структури, для кожного поля і для
кожного методу.

Ціна, яку не вдалося прочитати, — ще одна невдача. Додайте до `AppError` варіант `Price(String)`, до `match` у
`describe` рядок, а до `match` в `exit_code` ще один шаблон:

```rust
        AppError::Price(word) => format!("`{word}` is not a price"),
```

```rust
        | AppError::Price(_) => 2,
```

Тепер сама команда. Додайте функцію:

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

і зробіть ці рядки першими в `run`:

```rust
    if args.len() > 2 && args[1] == "cost" {
        return show_cost(&args[0], &args[2..]);
    }
```

У тексті підказки (usage) теж згадайте `cost <price>...`.

```bash
cargo run -- readings.txt cost 26
```

```text
2026-02-28: 140 units cost 3640
2026-03-31: 150 units cost 3900
2026-04-30: 60 units cost 1560
```

Суми поки що в копійках. На гроші вони стануть схожі на кроці 4.

### Крок 2: друга ціна і що між ними спільного

Ціна зі сходинками — це інший тип з іншими полями. Але програмі від обох потрібно те саме: «скільки коштують ці
одиниці?» і «як тебе назвати?». Запишіть це як трейт. У `price.rs` поставте над `Flat`:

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

`cost` і `label` закінчуються крапкою з комою: кожен тип має принести свої. У `line` є тіло, тобто реалізація **за
замовчуванням**: тип отримує її задарма, але може написати й власну.

Замініть `impl Flat` і додайте другу ціну:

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

`impl Price for Flat` читається так: «`Flat` уміє те, чого просить `Price`». Власного `pub` методи вже не мають: їх
видно там, де видно трейт. `units.min(self.limit)` — це менше з двох чисел.

У `main.rs` напишіть `use price::{Flat, Price, Steps};`. Трейт теж треба назвати: без цього компілятор не бачить його
методів. Потім замініть `show_cost`:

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

`print_cost` — **узагальнена** (generic) функція. `<P: Price>` читайте як «для будь-якого типу `P`, що має трейт
`Price`». Частина після двокрапки — це **обмеження** (bound), і воно діє в обидва боки: передати можна лише тип із цим
трейтом, а сама функція може робити з `price` лише те, що трейт перелічує. Такі самі дужки ви вже бачили з іншого
боку: `Vec<Reading>` — це узагальнений `Vec`, у який підставили один тип.

```bash
cargo run -- readings.txt cost 20/100/35
```

```text
20 up to 100 units, then 35
2026-02-28: 140 units cost 3400
2026-03-31: 150 units cost 3750
2026-04-30: 60 units cost 1200
```

### Крок 3: кілька цін в одному списку

Гляньте на `show_cost`: `print_cost(&readings, &price)` стоїть там двічі. Кортить написати
`let price = if parts.len() == 1 { Flat { ... } } else { Steps { ... } };` і викликати функцію один раз. Компілятор
відмовляє:

```text
error[E0308]: `if` and `else` have incompatible types
```

У змінної один тип, а `Flat` і `Steps` — це два, ще й різного розміру в пам'яті. У `Vec` правило таке саме, а щоб
порівнювати ціни, нам потрібен їх список. Вихід: покласти кожну ціну в коробку і сказати лише, що вона вміє:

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

`Box::new(value)` кладе значення в купу (heap) і тримає вказівник на нього. Усі вказівники одного виду мають однаковий
розмір, тому `Box<dyn Price>` — це **один** тип, хоч би що лежало всередині. `dyn Price` означає «якийсь тип із трейтом
`Price`; який саме, з'ясується, коли програма працюватиме».

Тепер решта: сума за однією ціною, рядки для однієї ціни та порівняння.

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

`price.as_ref()` позичає те, що лежить у коробці, і дає `&dyn Price`. `(u64, String)` — це **кортеж** (tuple): два
значення, які ходять разом. `least` позичено, тож `*least` бере для порівняння саме число.

```bash
cargo run -- readings.txt cost 26 20/100/35
```

```text
26 for each unit: 9100
20 up to 100 units, then 35: 8350
cheapest: 20 up to 100 units, then 35
```

### Крок 4: гроші, схожі на гроші

`8350` легко прочитати неправильно, і ніщо не заважає додати копійки до одиниць: і те, й те числа. Дайте грошам власний
тип. У `price.rs` додайте вгорі `use std::fmt;`, а тоді:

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

- `struct Money(pub u64)` — це структура, у якої поле не має назви, лише номер `0`: `money.0`.
- `{}` у `println!` — теж трейт: `Display` зі стандартної бібліотеки. Напишіть `fmt` один раз, і `Money` запрацює в
  `println!` і `format!` та отримає `to_string()`. `write!` — це `format!`, який пише у `f`, а `{:02}` означає
  «щонайменше дві цифри, з нулем попереду».
- `#[derive(...)]` просить компілятор написати трейти за вас: `PartialEq` дає `==`, `PartialOrd` дає `<`, `Debug` дає
  `{:?}`, а `Copy` дозволяє копіювати маленьке значення замість переміщення.

Нехай `cost` повертає `Money`: у трейті й в обох типах. Тіла стають такими:

```rust
        Money(u64::from(self.cents) * u64::from(units))
```

```rust
        Money(u64::from(self.low) * u64::from(cheap) + u64::from(self.high) * u64::from(rest))
```

Тепер зберіть, і нехай компілятор проведе вас по `main.rs`: він назве кожне місце, де гроші досі вважаються просто
числом. Їх небагато: `use price::{Flat, Money, Price, Steps};`, далі `total` повертає `Money` (додавайте
`price.cost(units).0`, а в кінці поверніть `Money(cents)`), а `best` стає `Option<(Money, String)>`. Рядок
`money < *least` лишається як був, бо `Money` має `PartialOrd`.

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

## 4. Зламайте

У `price.rs` видаліть з `impl Price for Flat` увесь метод `label` і зберіть:

```bash
cargo build
```

```text
error[E0046]: not all trait items implemented, missing: `label`
```

А з `line` сталося б те саме? Ні: у нього є тіло за замовчуванням. Поверніть `label`.

Потім у `total` замініть `price: &dyn Price` на `price: dyn Price`. Чого бракує самому `dyn Price`, але має вказівник на
нього? Прочитайте перший рядок помилки й поверніть `&`.

## Узагальнення чи `dyn`

[Два способи викликати метод трейту](pictures.yaml#dispatch)

- **Узагальнення**, `fn f<P: Price>(price: &P)`: компілятор пише окрему копію функції для кожного типу, з яким ви її
  викликаєте. Це швидко, і це звичайний вибір, коли в кожному виклику тип один.
- **`dyn`**, `&dyn Price` або `Box<dyn Price>`: копія функції одна, а потрібний метод програма знаходить у таблиці вже
  під час роботи. Беріть його, коли різні типи лежать в одному списку або коли тип стає відомим лише з вхідних даних, як
  тут.

> Розетці байдуже, що в неї вмикають — чайник, лампу чи зарядку: їй важливо лише, щоб вилка мала потрібну форму. Ця
> форма і є трейт. Розетка, зроблена під один прилад, схожа на узагальнену функцію, у яку підставили один тип, а
> подовжувач, куди поруч увімкнули й лампу, й зарядку, — на `Vec<Box<dyn Trait>>`. Де порівняння не працює: у справжню
> розетку можна встромити кривий перехідник і вибити автомат, а Rust перевіряє кожну вилку ще до запуску програми.

## Короткі правила

- Починайте зі звичайної структури з методами. Трейт пишіть тоді, коли так само треба працювати з **другим** типом.
- Просіть лише ті трейти, якими користуєтеся: `T: PartialOrd`, якщо порівнюєте, `T: Display`, якщо друкуєте.
- Число зі змістом (гроші, метри, ідентифікатор) заслуговує на власний тип.
- Що компілятор може написати сам, те беріть через `derive`. `Display` пишіть самі: лише ви знаєте, який вигляд має
  бачити людина.

## 5. Ваша черга

Два інструменти для вправ. `Self` усередині `impl` — це сам тип, а функцію без `self` викликають через `::`, як-от
`Parcel::cube(15, 700)`; одну таку ви вже знаєте: `Vec::new()`. А `a.div_ceil(b)` ділить і округлює вгору:
`7_u32.div_ceil(3)` дорівнює 3.

Сім задач про посилки й тих, хто їх возить, у [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p traits -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

Наступний блок стандартного курсу — «Ітератори та замикання»: що вміє `|pair|` і скільки одиниць пішло за кожен місяць.

За бажанням: «Трейти: глибше» (`+` для власного типу, сортування за власним правилом, які трейти працюють як `dyn`,
`Send` і `Sync`). Відкрийте, коли компілятор скаже, що трейт не «dyn compatible» або що тип не `Sized`.
