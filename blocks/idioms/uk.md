# Ідіоми та безпека типів

> **Спочатку потрібно:** [Тестування](../testing/uk.md).

Програма мовчки приймає `add 31.12.2026 60`. Це ж таки день, просто записаний інакше. Шкода випливе за кілька тижнів і в
іншій команді. У цьому блоці такі помилки переїдуть до вхідних дверей, а деякі й узагалі зникнуть із програми: вони
перестануть компілюватися.

**Коротко:** перевіряйте вхідні дані **один раз**, там, де вони заходять, і зберігайте результат у типі, який не вміщає
нічого хибного. Далі жодній функції не треба питати знову.

**Нове тут:** власний тип навколо тексту чи числа (**newtype**), приватні поля, шаблони зрізів, команди як enum, «parse,
don't validate».

## 1. Запустіть

Спершу шкода. У вашому `meterbook`, яким він був наприкінці минулого разу, з копією показників:

```bash
cp readings.txt copy.txt
cargo run -- copy.txt add 31.12.2026 60
cargo run -- copy.txt months
```

З показниками курсу програма друкує:

```text
2026-01: 62
2026-02: 123
2026-03: 131
2026-04: 33
31.12.2: 19
most in: 2026-03, 2026-02
```

Місяць на ім'я `31.12.2`. Жоден тест не впав, помилки не було, а файл зіпсовано. Тепер програма цього блоку, у теці
курсу й зі свіжим файлом:

```bash
mkdir -p target
cp blocks/idioms/code/data/readings.txt target/idioms.txt
cargo run -p idioms -- target/idioms.txt add 31.12.2026 60
```

```text
error: `31.12.2026` is not a day, write it as 2026-03-31
```

## 2. Передбачте

Останній показник у файлі: `2026-04-26 41`. Що відповість кожна команда? Запишіть три рядки, а тоді запустіть.

```bash
cargo run -p idioms -- target/idioms.txt add 2027-02-29 60
cargo run -p idioms -- target/idioms.txt add 2026-04-26 60
cargo run -p idioms -- no-such-file.txt cost x
```

<details>
<summary>Відповіді</summary>

```text
error: `2027-02-29` is not a day, write it as 2026-03-31
error: not added: there is already a reading of 2026-04-26
error: `x` is not a price
```

2027 рік не високосний. У третій команді хибні дві речі, файл і ціна. Названо ціну, бо програма тепер читає всю команду
**до** того, як торкнутися файлу.

</details>

## 3. Зберіть

Далі у своєму `meterbook`. Готова бібліотека: [`code/src/meterbook.rs`](code/src/meterbook.rs), а поруч із нею
[`day.rs`](code/src/meterbook/day.rs) і [`price.rs`](code/src/meterbook/price.rs).

### Крок 1: день, який завжди день

`day: String` вміщає що завгодно: `31.12.2026`, `yesterday`, порожнечу. Тож дайте дню власний тип, у новому файлі
`src/day.rs`:

```rust
use std::fmt;

/// A day of the calendar, written as `2026-03-31`. The only way to get one is [`Day::parse`].
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Day(String);

impl Day {
    /// `None` when `text` is not written like `2026-03-31`, or when there is no such day.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts[..] else {
            return None;
        };
        let year = number(year, 4)?;
        let month = number(month, 2)?;
        let day = number(day, 2)?;
        if day == 0 || day > days_in(year, month)? {
            return None;
        }
        Some(Self(text.to_string()))
    }

    /// The month of this day, `2026-03`.
    #[must_use]
    pub fn month(&self) -> &str {
        &self.0[..7]
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A number of exactly `length` digits.
fn number(text: &str, length: usize) -> Option<u32> {
    if text.len() != length || !text.chars().all(|sign| sign.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok()
}

fn days_in(year: u32, month: u32) -> Option<u32> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => Some(29),
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        _ => None,
    }
}
```

- `struct Day(String)` — це **newtype**: одне значення в обгортці з назвою. Під час роботи програми вона нічого не
  коштує.
- Перед `String` немає `pub`. Поза цим файлом ніхто не напише `Day("whenever".to_string())`: двері одні, `parse`, а
  `parse` перевіряє. Тож у кого в руках `Day`, у того справжній день.
- `let [year, month, day] = parts[..] else` розбирає список на частини, якщо в ньому рівно три елементи.
- `month()` може просто взяти перші сім байтів. Питання «а якщо текст коротший?» більше не існує.
- `PartialOrd` порівнює тексти зліва направо. У такому записі, коли рік спереду, а цифр завжди дві, пізніший день — це й
  більший текст.

У `lib.rs` додайте `pub mod day;` і `use day::Day;`, а поле змініть на `day: Day`. Тепер зберіть, і хай вас ведуть
помилки: кожна називає місце, де за день мали якийсь текст. У `parse_line`, перед значенням:

```rust
    let Some(day) = Day::parse(parts[0]) else {
        return Err(LineError::NotADay(parts[0].to_string()));
    };
```

`LineError` отримує варіант `NotADay(String)`, а `reason` — текст для нього. `highest` і `uses` повертають `&Day` замість
`&str`; `.as_str()` там зникає. А `by_month` втрачає свій аварійний вихід:

```rust
        *months.entry(day.month()).or_insert(0) += units;
```

Дні тепер можна порівнювати, тож іще одне правило коштує одного рядка. У `add`, першою гілкою:

```rust
        Some(last) if reading.day <= last.day => Err(AppError::NotLater(last.day.clone())),
```

(і до нього новий варіант `NotLater(Day)` в `AppError`, текст у `describe` та код 2.)

У ваших тестах дні записано як `a` і `b`. Тепер вони падають, і правильно роблять: це вже не день. Дайте їм справжні. А
один тест можна видалити, той, що про закороткий день. Те, від чого він беріг, більше не може статися.

### Крок 2: числа, які не переплутати

```rust
pub struct Steps {
    pub low: u32,
    pub limit: u32,
    pub high: u32,
}
```

Два з них — копійки, одне — одиниці, але для компілятора всі три однакові. Хто переставить `limit` і `high`, отримає
хибний рахунок і жодної помилки. У `price.rs` уже є `Money`; дайте назву й одиницям:

```rust
/// How much was used between two readings.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Units(pub u32);
```

```rust
pub struct Steps {
    pub low: Money,
    pub limit: Units,
    pub high: Money,
}
```

`Flat` отримує `pub each: Money`, а `cost` і `line` приймають `units: Units`. Усередині `.0` дає саме число:

```rust
    fn cost(&self, units: Units) -> Money {
        let cheap = units.0.min(self.limit.0);
        let rest = units.0 - cheap;
        Money(self.low.0 * u64::from(cheap) + self.high.0 * u64::from(rest))
    }
```

Тут поле **має** `pub`: кількістю може бути будь-яке число, тож перевіряти нічого. Усю роботу робить сама назва.
`parse_price` тепер розбирає слово так само, як `Day::parse`:

```rust
    let parts: Vec<&str> = word.split('/').collect();
    match parts[..] {
        [each] => Ok(Box::new(Flat {
            each: Money(parse_number(each, word)?.into()),
        })),
        [low, limit, high] => Ok(Box::new(Steps {
            low: Money(parse_number(low, word)?.into()),
            limit: Units(parse_number(limit, word)?),
            high: Money(parse_number(high, word)?.into()),
        })),
        _ => Err(AppError::Price(word.to_string())),
    }
```

`.into()` перетворює `u32` на `u64`, який тримає `Money`.

### Крок 3: команда як значення

`run` обросла умовами, по одній на команду: `args.len() > 2 && args[1] == "cost"`, `args.len() == 2 && ...`. Зробіть із
командою те саме, що з днем: прочитайте її один раз і отримайте правильне значення.

```rust
/// What the user wants, with everything it needs already checked.
enum Command {
    Report,
    Add(Reading),
    Cost(Vec<Box<dyn Price>>),
    Months,
}

/// Turn the words after the file name into a command. What is wrong is refused here.
fn parse_command(words: &[String], clock: &dyn Clock) -> Result<Command, AppError> {
    let Some((name, rest)) = words.split_first() else {
        return Ok(Command::Report);
    };
    match name.as_str() {
        "add" => Ok(Command::Add(parse_reading(rest, clock)?)),
        "cost" if !rest.is_empty() => {
            let prices: Result<Vec<_>, AppError> =
                rest.iter().map(|word| parse_price(word)).collect();
            Ok(Command::Cost(prices?))
        }
        "months" if rest.is_empty() => Ok(Command::Months),
        _ => Err(AppError::Usage),
    }
}
```

`parse_reading` — це перша половина колишньої `add_and_save`:

```rust
/// The reading that `words` describe. The word `today` stands for the day.
fn parse_reading(words: &[String], clock: &dyn Clock) -> Result<Reading, AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    parse_line(&words.join(" ")).map_err(AppError::Input)
}
```

А `run` тепер можна читати вголос:

```rust
pub fn run(args: &[String], clock: &dyn Clock) -> Result<Vec<String>, AppError> {
    let Some((path, words)) = args.split_first() else {
        return Err(AppError::Usage);
    };
    let command = parse_command(words, clock)?;
    let mut readings = load(path)?;
    match command {
        Command::Report => Ok(report(&readings)),
        Command::Add(reading) => {
            add(&mut readings, reading)?;
            save(path, &readings)?;
            Ok(report(&readings))
        }
        Command::Cost(prices) => Ok(show_cost(&readings, &prices)),
        Command::Months => Ok(show_months(&readings)),
    }
}
```

`show_cost(readings: &[Reading], prices: &[Box<dyn Price>])` і `show_months(readings: &[Reading])` тепер повертають
звичайний `Vec<String>`. `Result` вони втратили, бо зламатися там уже нічому. Це й є винагорода: помилки переїхали на
край, а всередині стало просто. Ідея називається **parse, don't validate** («розбирай, а не лише перевіряй»): не просто
подивитися, чи дані добрі, а перетворити їх на тип, який це доводить.

> У гардеробі ви один раз здаєте пальто й отримуєте номерок. Потім ніхто не питає, чи пальто ваше: доказ — номерок. `Day`
> теж такий номерок: мати його можна, лише якщо хтось уже подивився. Де порівняння не працює: номерок можна підробити, а
> повз приватне поле компілятор не пропустить нікого.

## 4. Зламайте

Спробуйте обійти перевірку. У `parse_line` напишіть

```rust
    let day = Day(parts[0].to_string());
```

```text
error[E0423]: cannot initialize a tuple struct which contains private fields
```

Хоч би як хтось поспішав, у цьому файлі повз `parse` дороги немає. Поверніть як було, а тоді видаліть у `run` рядок
`Command::Months => ...`:

```text
error[E0004]: non-exhaustive patterns: `Command::Months` not covered
```

У колишньому ланцюжку з `if` забутої команди ніхто б не помітив. Тому в цьому `match` і немає гілки `_`: коли ви додасте
команду, компілятор покаже кожне місце, яке має про неї знати. І це поверніть.

## Короткі правила

- Текст іззовні (аргументи, файли, запити) стає вашим власним типом **на краю**. Усередині працюють лише з цими типами.
- Приватне поле і `parse`, коли дозволені не всі значення. Публічне поле, коли важлива тільки назва.
- Стани, які виключають один одного, кладіть в `enum`, кожен із потрібними йому даними. Три `bool` дають вісім комбінацій,
  і більшість із них не має змісту.
- У `match` на власному enum називайте всі варіанти, а не пишіть `_`.
- Не загортайте все підряд. Newtype вартий того, коли сплутати легко й дорого: ідентифікатори, одиниці виміру, гроші,
  перевірений текст. Індекс у циклі може лишатися `usize`.

Часто потрібний тип уже існує: `Day` у крейті для дат кращий за наш. Пошукайте, перш ніж писати свій.

## 5. Ваша черга

П'ять задач про кінотеатр, у [`code/src/lib.rs`](code/src/lib.rs): адреса пошти, місце в залі, повернення грошей,
бронювання з трьома станами й команди людини за касою.

```bash
cargo test -p idioms -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

За бажанням: «Ідіоми: глибше» (стани, які перевіряє компілятор, будівники, як забрати значення з-під `&mut`, `impl Trait`
і що потрібно бібліотеці, на якій будують інші). Відкрийте, коли ваш код викликатиме хтось інший.
