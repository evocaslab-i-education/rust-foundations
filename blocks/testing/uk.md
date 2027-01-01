# Тестування

> **Спочатку потрібно:** [Ітератори та замикання](../iterators/uk.md).

Програма вже чимало вміє: читає, перевіряє, додає, зберігає, рахує гроші. Щоразу, коли ви змінюєте щось одне, може
мовчки зламатися інше. Перевіряти щоразу всі команди руками ви не станете. У цьому блоці програма отримує тести, які це
помітять.

**Коротко:** правила переїжджають у **бібліотеку**, яка нічого не друкує і не знає, котра година. Маленькі тести
перевіряють по одному правилу зсередини, а кілька великих користуються програмою ззовні, з файлом і годинником, які
обирає сам тест.

**Нове тут:** бібліотека і програма в одному пакеті, `pub`, таблиця випадків, тести в `tests/`, підставний годинник,
приклади в коментарях, які запускаються як тести.

## 1. Запустіть

У теці курсу:

```bash
mkdir -p target
cp blocks/testing/code/data/readings.txt target/tests.txt
cargo run -p testing -- target/tests.txt add today 60
```

Останній період закінчується **сьогодні**; у мене це було

```text
2026-04-26 .. 2026-12-26: used 19
```

У вас день буде інший. То як тестувати програму, яка щодня відповідає по-іншому? Спершу її тести:

```bash
cargo test -p testing
```

```text
running 13 tests
test meterbook::price::tests::money_always_has_two_digits_after_the_point ... ok
...
running 3 tests
test a_refused_reading_leaves_the_file_alone ... ok
test add_today_takes_the_day_from_the_clock ... ok
test the_program_reports_a_missing_file ... ok
```

Тут кілька груп: тести всередині бібліотеки, тести в теці `tests/` і приклади з коментарів. Шість із позначкою
`ignored` — це ваші вправи.

## 2. Передбачте

Відкрийте [`code/src/meterbook.rs`](code/src/meterbook.rs) і навмисно зламайте правило: у `highest` замініть
`units > most` на `units >= most`. Програма й далі збирається, і для нашого файлу друкує те саме.

Чи впаде якийсь тест? Який, судячи з назви? Запишіть і знову запустіть `cargo test -p testing`.

<details>
<summary>Що станеться</summary>

Упаде `the_first_of_equal_periods_is_the_highest`, і тільки він. З `>=` із двох рівних періодів перемагає **останній**, а
в нашому файлі двох однакових найбільших немає, тож руками ви б цього не помітили.

</details>

Поверніть як було. Саме так дізнаються, чи тест чогось вартий: зламати правило і подивитися, чи він про це скаже.

## 3. Зберіть

Далі у своєму пакеті `meterbook`. Готова програма — це [`code/src/main.rs`](code/src/main.rs) з бібліотекою
[`code/src/meterbook.rs`](code/src/meterbook.rs), а програма після кроку 1 лежить у
[`code/examples`](code/examples/step1/main.rs).

### Крок 1: повертати рядки, друкувати в одному місці

Подивитися на екран тест не може, а на значення може. Тож функції перестають друкувати й повертають рядки:

```rust
fn report(readings: &[Reading]) -> Vec<String> {
    let mut lines: Vec<String> = readings
        .windows(2)
        .map(|pair| {
            let text = match use_between(&pair[0], &pair[1]) {
                Use::Units(units) => format!("used {units}"),
                Use::NewMeter => "new meter".to_string(),
                Use::WentDown => "the reading went down".to_string(),
            };
            format!("{} .. {}: {text}", pair[0].day, pair[1].day)
        })
        .collect();
    lines.push(match highest(readings) {
        Some((day, units)) => format!("highest: {units} units, up to {day}"),
        None => "nothing to compare yet".to_string(),
    });
    lines
}
```

`print_cost` отримує нову назву, бо вже не друкує:

```rust
fn cost_lines(readings: &[Reading], price: &dyn Price) -> Vec<String> {
    let mut lines = vec![price.label()];
    for (day, units) in uses(readings) {
        lines.push(format!("{day}: {}", price.line(units)));
    }
    lines.push(format!("total: {}", total(readings, price)));
    lines
}
```

Тепер самі зробіть те саме з `show_cost` і `show_months`. Обидві повертають `Result<Vec<String>, AppError>`: почніть із
порожнього `lines`, кожен `println!(...)` перетворіть на `lines.push(format!(...))`, а закінчіть на `Ok(lines)`.

`run` передає рядки далі. Змініть її перший рядок і кінець:

```rust
fn run(args: &[String]) -> Result<Vec<String>, AppError> {
```

```rust
    Ok(report(&readings))
```

а друкує тільки `main`. Її перша гілка стає такою:

```rust
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
```

Один зі старих тестів порівнює весь результат `run(&[])`; тепер він бере звідти лише помилку:
`run(&[]).err().map(|error| exit_code(&error))` дорівнює `Some(2)`. Кожна команда друкує те саме, що й досі.

### Крок 2: бібліотека і тонка програма

У пакеті може бути і те, і те: `src/lib.rs` — бібліотека, `src/main.rs` — програма, яка нею користується. Бібліотека
називається так само, як пакет.

1. Перейменуйте `src/main.rs` на `src/lib.rs`. `price.rs` лишається на місці.
2. Виріжте з `lib.rs` функцію `main`, а разом із нею рядки `use` для `env` та `ExitCode`.
3. Створіть новий короткий `src/main.rs` із `main` і таким початком:

```rust
use std::env;
use std::process::ExitCode;

use meterbook::{describe, exit_code, run};
```

Зберіть. Компілятор каже, що `describe`, `exit_code` і `run` **приватні**: бібліотека показує лише те, що позначене
`pub`. Напишіть `pub` перед цими трьома функціями, перед `enum AppError` та `enum LineError` (це частина того, що
повертає `run`) і перед `mod price;`. Решта лишається схованою, і ви можете будь-коли її перейменувати, нікому нічого не
зламавши.

### Крок 3: таблиця випадків

`use_between` тримає головне правило програми, і випадків у ньому чотири. У чотирьох копіях тесту було б не видно, чим
вони різняться, тож складіть випадки в список. У `mod tests` файлу `lib.rs`:

```rust
    #[test]
    fn a_difference_has_one_of_three_meanings() -> Result<(), AppError> {
        let cases = [
            ("a 10\nb 15\n", Use::Units(5)),
            ("a 10\nb 10\n", Use::Units(0)),
            ("a 10\nb 9\n", Use::WentDown),
            ("a 10\nb 3 new\n", Use::NewMeter),
        ];
        for (text, expected) in cases {
            let readings = parse_text(text)?;
            assert_eq!(
                use_between(&readings[0], &readings[1]),
                expected,
                "text {text:?}"
            );
        }
        Ok(())
    }
```

- Текст у кінці `assert_eq!` друкується, коли випадок не пройшов. Без нього ви б не знали, **який** це був рядок.
- Тест може повертати `Result`, тож у ньому працює `?`. `Err` провалює тест.
- Назва каже правило, а не функцію. Коли тест падає, вже з назви видно, що зламано.
- Те, що потрібно тестові, допишіть у рядок `use super::{...}` вище.

Погляньте на межі: тут є і 0 одиниць, і на одну менше. Більшість помилок живе саме на таких межах.

### Крок 4: годинник приходить ззовні

Ми хочемо `add today 60`. Але тестові, який питає справжній годинник, щодня була б потрібна інша відповідь. Тому
бібліотека питає не комп'ютер, а **того, кого їй дали**. У `lib.rs`:

```rust
/// Where the day comes from.
pub trait Clock {
    /// Today, written as `2026-03-31`.
    fn today(&self) -> String;
}

/// Add the reading that `words` describe and save the file. The word `today` stands for the day.
fn add_and_save(
    path: &str,
    readings: &mut Vec<Reading>,
    words: &[String],
    clock: &dyn Clock,
) -> Result<(), AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}
```

`run` отримує такий самий другий параметр, `clock: &dyn Clock`, і передає його далі: `&args[2..], clock`. Приберіть
рядок із `run(&[])` з `a_missing_file_has_exit_code_1` у `lib.rs` (і `run` із `use super::{...}`): у кроці 5 `run`
перевірятимуть тести ззовні, із підставним годинником.

Справжній годинник належить програмі. Стандартна бібліотека не знає календарних днів, тож візьміть крейт:

```bash
cargo add jiff@1.1.1
```

У `main.rs` додайте `Clock` до назв із `meterbook`, а далі:

```rust
/// The clock of this computer.
struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> String {
        jiff::ZonedDateTime::now().date().to_string()
    }
}
```

`main` викликає `run(&args, &SystemClock)`. Спробуйте зі своїм файлом: `cargo run -- readings.txt add today 60`.

### Крок 5: уся програма ззовні

Створіть поруч із `src` теку `tests`, а в ній файл `program.rs`. Кожен файл там — окрема програма, яка користується вашою
бібліотекою, як стороння людина: бачить лише те, що `pub`.

```rust
use std::fs;
use std::process::Command;

use meterbook::{Clock, exit_code, run};
```

```rust
/// A clock that always shows the same day.
struct FixedClock;

impl Clock for FixedClock {
    fn today(&self) -> String {
        "2026-05-01".to_string()
    }
}

/// Write a file for one test and return its path. Tests run at the same time: give each its own name.
fn new_file(name: &str, text: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, text).expect("the test can write its file");
    path
}

/// The arguments as `run` wants them.
fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn add_today_takes_the_day_from_the_clock() {
    let path = new_file("today.txt", "2026-04-26 100\n");
    let lines = run(&args(&[&path, "add", "today", "140"]), &FixedClock).unwrap_or_default();
    assert_eq!(
        lines,
        [
            "2026-04-26 .. 2026-05-01: used 40",
            "highest: 40 units, up to 2026-05-01"
        ]
    );
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n2026-05-01 140\n");
}
```

- `FixedClock` — **підставний** об'єкт (fake): він заступає справжній і завжди відповідає однаково. Для тесту навіки
  перше травня.
- `CARGO_TARGET_TMPDIR` — тека, яку Cargo створює для таких тестів. `env!` вставляє її шлях у програму під час збирання.
- `expect` зупиняє тест із вашим повідомленням, коли щось не вдалося. У тесті це правильно: без файлу йому нічого
  перевіряти. У самій програмі ви б повернули помилку.

Наступний тест важливіший, ніж здається, бо перевіряє те, чого **не** має статися:

```rust
#[test]
fn a_refused_reading_leaves_the_file_alone() {
    let path = new_file("refused.txt", "2026-04-26 100\n");
    let error = run(&args(&[&path, "add", "today", "90"]), &FixedClock).err();
    assert_eq!(error.map(|error| exit_code(&error)), Some(2));
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n");
}
```

А ще один тест запускає готову програму, як це зробив би термінал. Лише він бачить код завершення і те, куди йде текст:

```rust
#[test]
fn the_program_reports_a_missing_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_meterbook"))
        .arg("no-such-file.txt")
        .output()
        .expect("the program starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty(), "errors do not go to stdout");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.starts_with("error: cannot read the file"), "{said}");
}
```

`CARGO_BIN_EXE_meterbook` — це шлях до вашої зібраної програми; останнє слово — її назва. Тепер запустіть `cargo test`.

> На авіатренажері інструктор сам задає грозу й годину, і пілот десять разів відпрацьовує ту саму посадку. Негоди ніхто
> не чекає. `FixedClock` — така гроза на замовлення. Де порівняння не працює: тренажер роблять якомога схожішим на
> справжній літак, а підставний об'єкт якомога простішим. Про справжній годинник він нічого не каже: той ви пробуєте
> самі, один раз.

## 4. Зламайте

У `tests/program.rs` спробуйте дістатися до функції, яка не `pub`:

```rust
use meterbook::use_between;
```

```text
error[E0603]: function `use_between` is private
```

Це не перешкода, а знак. Або правило можна перевірити через `run`, або його тестові місце всередині бібліотеки, у
`mod tests`, де `use super::...` бачить і приватне. Не пишіть `pub` лише заради тесту. Приберіть цей рядок.

## Короткі правила

- Багато маленьких тестів правил у `mod tests`, кілька тестів усієї програми в `tests/`. Маленькі швидкі й точно кажуть,
  що зламалося; великі показують, що частини пасують одна до одної.
- Перевіряйте, що програма обіцяє, а не як вона це робить. Тоді нутрощі можна переписати, а тести лишаться.
- Знайшли помилку? Спершу напишіть тест, який через неї падає, а потім виправте. Непомітно вона вже не повернеться.
- Те, що щоразу відповідає по-іншому (годинник, мережа, випадковість), приходить ззовні: значенням, якщо досить одного,
  або трейтом, якщо код сам вирішує, чи питати і коли.
- Тести виконуються **одночасно**. Два тести, що пишуть в один файл, падають час від часу, а це гірше, ніж завжди.

Стане в пригоді: `cargo test today` запускає лише тести, у назві яких є `today`. `cargo test -- --nocapture` показує ще й
те, що друкують успішні тести.

> **За бажанням: приклади, які не застарівають.** Блок коду в `///`-коментарі бібліотеки — теж тест, його називають
> **doc test**. Один такий є над `Money` у [`price.rs`](code/src/meterbook/price.rs). Якщо `Money` зміниться, а приклад
> ні, `cargo test` впаде.

## 5. Ваша черга

Шість функцій у [`code/src/lib.rs`](code/src/lib.rs): про тексти, крамницю та сторінки. Цього разу спершу прочитайте їхні
тести в [`code/tests/exercises.rs`](code/tests/exercises.rs): там є таблиці, сталий годинник і підставний об'єкт, який
записує, що йому сказали. У вправі 5 один тест перевіряє не приклад, а **правило** на 500 вигаданих текстах.

```bash
cargo test -p testing -- --ignored
```

Потім навпаки: візьміть одну розв'язану вправу, трохи зламайте її і подивіться, чи помітить це тест.

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

За бажанням: «Інструменти» (можливості пакета, робочі простори, перевірка залежностей і бібліотеки, які самі вигадують
випадки для тестів). Відкрийте, коли у вашої програми з'являться перші більші залежності.
