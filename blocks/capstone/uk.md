# Підсумковий проєкт

> **Спочатку потрібно:** [Екосистема](../ecosystem/uk.md), [Ідіоми та безпека типів](../idioms/uk.md).

Настав час власної програми: від ідеї до дня, коли ви покажете її іншим. Кроків уже ніхто не підкаже, і саме це найважче. Тож спершу
подивіться, як невеликий проєкт виростає з нуля, а потім зробіть те саме зі своїм.

**Коротко:** спершу один тонкий шлях через усю програму, з тестом. Потім дія за дією. Потім усе, що може піти не так.

**Нове тут:** як зменшити ідею до посильної, «ходячий скелет», етапи, перевірка власного коду.

Наша оцінка, ще не виміряна: година на збирання на початку, десять на ваш власний проєкт.

## 1. Запустіть

Ви позичаєте людям свої речі й забуваєте кому. Приклад пам'ятає:

```bash
cargo run -q -p capstone -- lent.json lend drill Ira
cargo run -q -p capstone -- lent.json lend tent Oleh
cargo run -q -p capstone -- lent.json lend drill Marta
cargo run -q -p capstone -- lent.json list
cargo run -q -p capstone -- lent.json back drill
```

```text
drill is with Ira now
tent is with Oleh now
error: drill is out already: Ira has it
drill: Ira
tent: Oleh
drill is back from Ira
```

## 2. Передбачте

1. Ви ще раз пишете `back drill`. Що скаже програма?
2. Хтось відрізав половину файлу `lent.json`. Ви пишете `lend saw Ira`. Що має статися, а чого статися не повинно?

<details>
<summary>Відповіді</summary>

1. `error: drill is not lent to anybody`.
2. Програма має сказати, що файл пошкоджено, і не чіпати його. Вона не повинна почати з порожнього списку й записати його поверх
   старого. У частині 4 ви побачите, як легко це стається.

</details>

Перш ніж іти далі, видаліть `lent.json`.

## 3. Зберіть

`cargo new lent` і п'ять етапів. У вашому проєкті будуть ті самі п'ять.

### Крок 1: ідея на пів сторінки

Ще до коду запишіть у `README.md` три речі:

```markdown
Who has my things?

For: me. I lend tools to neighbours and forget to whom.
It can: lend a thing, take it back, list what is out.
It will not: send reminders, know dates, serve several users.
```

Тобто: для кого програма, що вона вміє і чого не робитиме. Останній рядок найважливіший. Кожне «не робитиме» — це заощаджений тиждень. Трьох
дій досить. Якщо ваша ідея звучить як «магазин з акаунтами, оплатою й застосунком», візьміть один її куточок: список товарів на складі.

### Крок 2: ходячий скелет

Тепер найтонша програма, яка проходить увесь шлях: від слів користувача через правило до відповіді. Одна дія, і поки нічого не
зберігається:

```rust
use std::env;

/// What the user asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Lend { thing: String, to: String },
}

/// From words to a request: the only place that looks at raw input.
fn parse(args: &[&str]) -> Option<Request> {
    match args {
        ["lend", thing, to] => Some(Request::Lend {
            thing: thing.to_string(),
            to: to.to_string(),
        }),
        _ => None,
    }
}

/// The rules. No terminal here.
fn apply(request: &Request) -> String {
    match request {
        Request::Lend { thing, to } => format!("{thing} is with {to} now"),
    }
}

/// One whole use.
fn run(args: &[&str]) -> String {
    match parse(args) {
        Some(request) => apply(&request),
        None => "usage: lend <thing> <to>".to_string(),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    println!("{}", run(&args));
}
```

Спробуйте: `cargo run -- lend drill Ira`. Програма не вміє майже нічого, але вже має ту форму, яку матиме готова:

- **`parse`** перетворює текст на `Request`. Лише тут дивляться на сирі дані.
- **`apply`** містить правила. Вона не читає файлів і нічого не друкує.
- **`run`** — одне ціле використання. Вона повертає відповідь, тож на неї може глянути тест.
- **`main`** під'єднує все це до справжнього термінала.

```rust
#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn a_whole_use() {
        assert_eq!(run(&["lend", "drill", "Ira"]), "drill is with Ira now");
        assert_eq!(run(&["lend"]), "usage: lend <thing> <to>");
    }
}
```

Тут зробіть перший коміт. Відтепер програма працює *щодня* і щодня вміє трохи більше.

`cargo new` уже зробив теку репозиторієм Git, тому досить двох команд:

```bash
git add .
git commit -m "The walking skeleton"
```

[Будова програми](pictures.yaml#shape)

> Перш ніж будувати міст через струмок, кладуть одну дошку з берега на берег і переходять нею. Тепер ви знаєте, що тут можна перейти. Аж
> тоді черга поруччя. Де порівняння не працює: дошку врешті забирають. А скелет лишається і стає програмою.

### Крок 3: ядро, дія за дією

`cargo add serde --features derive`, `cargo add serde_json thiserror`. Спершу ростуть типи. Вони кажуть, що взагалі є, про що можна
попросити і в яких випадках програма відмовляє:

```rust
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use serde::{Deserialize, Serialize};

/// A thing that somebody else has now.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Loan {
    thing: String,
    to: String,
}

/// What the user asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Lend(Loan),
    Back(String),
    List,
}

/// Every way in which this program says no.
#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("usage: <file> lend <thing> <to> | back <thing> | list")]
    Usage,
    #[error("a name is empty")]
    EmptyName,
    #[error("{0} is out already: {1} has it")]
    AlreadyOut(String, String),
    #[error("{0} is not lent to anybody")]
    NotOut(String),
    #[error("{0}: {1}")]
    File(String, io::Error),
    #[error("{0} is damaged, nothing was changed: {1}")]
    Damaged(String, serde_json::Error),
}
```

`parse` перевіряє те, що приходить ззовні. Після неї порожніх назв уже немає, і жодне правило не мусить питати про це знову:

```rust
/// Text from outside, checked: a name with something in it.
fn name(text: &str) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::EmptyName);
    }
    Ok(text.to_string())
}

/// From words to a request: the only place that looks at raw input.
fn parse(args: &[&str]) -> Result<Request, AppError> {
    match args {
        ["lend", thing, to] => Ok(Request::Lend(Loan {
            thing: name(thing)?,
            to: name(to)?,
        })),
        ["back", thing] => Ok(Request::Back(name(thing)?)),
        ["list"] => Ok(Request::List),
        _ => Err(AppError::Usage),
    }
}
```

`run` поки лишається маленькою і щоразу починає з порожнього списку. `main` друкує відповідь або помилку:

```rust
fn run(args: &[&str]) -> Result<Vec<String>, AppError> {
    let mut loans = Vec::new();
    apply(&mut loans, parse(args)?)
}
```

```rust
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
```

Далі правила, по одному. Візьміть таке: *річ, якої немає вдома, не можна позичити ще раз*. Спершу напишіть до нього тест. Тест скелета
приберіть, він повернеться на кроці 4.

```rust
#[cfg(test)]
mod tests {
    use super::{AppError, Loan, Request, apply};

    fn loan(thing: &str, to: &str) -> Loan {
        Loan {
            thing: thing.into(),
            to: to.into(),
        }
    }

    #[test]
    fn a_thing_is_lent_once() {
        let mut loans = vec![loan("drill", "Ira")];
        let answer = apply(&mut loans, Request::Lend(loan("drill", "Oleh")));
        assert!(matches!(answer, Err(AppError::AlreadyOut(_, to)) if to == "Ira"));
        assert_eq!(loans, [loan("drill", "Ira")]);
    }
}
```

А ось `apply`. Спочатку пропустіть частину `if let Some(old)`, запустіть `cargo test` і подивіться, як тест падає. Потім допишіть її:

```rust
/// The rules. No file, no terminal: that is why they are easy to test.
fn apply(loans: &mut Vec<Loan>, request: Request) -> Result<Vec<String>, AppError> {
    match request {
        Request::Lend(new) => {
            if let Some(old) = loans.iter().find(|loan| loan.thing == new.thing) {
                return Err(AppError::AlreadyOut(new.thing, old.to.clone()));
            }
            let answer = format!("{} is with {} now", new.thing, new.to);
            loans.push(new);
            Ok(vec![answer])
        }
        Request::Back(thing) => {
            let Some(at) = loans.iter().position(|loan| loan.thing == thing) else {
                return Err(AppError::NotOut(thing));
            };
            let loan = loans.remove(at);
            Ok(vec![format!("{} is back from {}", loan.thing, loan.to)])
        }
        Request::List => Ok(loans
            .iter()
            .map(|loan| format!("{}: {}", loan.thing, loan.to))
            .collect()),
    }
}
```

Навіщо стільки мороки? Тест, якого ви ніколи не бачили червоним, може й нічого не перевіряти. Компілятор попереджає, що `File` і `Damaged`
ніде не створюють, а `fs` ніхто не використовує: вони чекають на крок 4. Комітьте після кожної дії, а не наприкінці.

### Крок 4: надійність

Програма має пам'ятати речі між двома запусками, а з файлами приходять несподіванки: файлу ще немає, він пошкоджений, диск заповнений.

```rust
/// Read the file. No file yet means: nothing is lent.
fn load(path: &str) -> Result<Vec<Loan>, AppError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(AppError::File(path.to_string(), error)),
    };
    serde_json::from_str(&text).map_err(|error| AppError::Damaged(path.to_string(), error))
}
```

Звичайний із цих випадків лише один: немає файлу під час першого запуску. Усі інші — помилки, і про них кажуть.

```rust
/// Write a new file next to the old one, then let it take the old one's place.
fn save(path: &str, loans: &[Loan]) -> Result<(), AppError> {
    let failed = |error: io::Error| AppError::File(path.to_string(), error);
    let text = serde_json::to_string_pretty(loans).map_err(|error| failed(error.into()))?;
    let new = Path::new(path).with_added_extension("new");
    fs::write(&new, text).map_err(failed)?;
    fs::rename(&new, path).map_err(failed)
}
```

Чому б не писати одразу у файл? Якщо програму зупинять на півдорозі, лишиться пів файлу. А так старий цілий, доки новий не готовий.

```rust
/// One whole use: check the words, read, apply the rules, write.
fn run(args: &[&str]) -> Result<Vec<String>, AppError> {
    let [path, words @ ..] = args else {
        return Err(AppError::Usage);
    };
    let request = parse(words)?;
    let changes = request != Request::List;
    let mut loans = load(path)?;
    let answer = apply(&mut loans, request)?;
    if changes {
        save(path, &loans)?;
    }
    Ok(answer)
}
```

Порядок важливий: якщо правило відмовляє, `?` виходить ще до `save`, і файл лишається, як був. `list` лише читає: він
не створює файлу й працює з файлом, який не можна змінювати.

Тепер повертається тест цілого використання. Він працює зі справжнім файлом, і в кожного тесту цей файл власний:

```rust
// At the top of `mod tests`:
use std::path::PathBuf;
use std::{env, fs, process};

use super::run;

// And below:
/// A file of its own for one test, removed at the end.
struct TestFile(PathBuf);

impl TestFile {
    fn new(name: &str) -> TestFile {
        TestFile(env::temp_dir().join(format!("capstone-{}-{name}.json", process::id())))
    }

    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for TestFile {
    fn drop(&mut self) {
        // Best effort: leftovers in the temporary folder do not matter.
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn a_whole_use_survives_a_restart() {
    let file = TestFile::new("whole");
    assert_eq!(
        run(&[file.path(), "lend", "drill", "Ira"]).unwrap(),
        ["drill is with Ira now"]
    );
    assert_eq!(run(&[file.path(), "list"]).unwrap(), ["drill: Ira"]);
    assert_eq!(
        run(&[file.path(), "back", "drill"]).unwrap(),
        ["drill is back from Ira"]
    );
    assert_eq!(run(&[file.path(), "list"]).unwrap(), Vec::<String>::new());
}
```

### Крок 5: завершення

Допишіть у `README.md`, як запустити програму, і один приклад із виведенням. А тоді чесна перевірка: чи запрацює вона в того, хто має лише
те, що є в git?

```bash
cargo fmt --check
cargo clippy -- -D warnings
git status --short
git clone . ../lent-fresh
cd ../lent-fresh
cargo test
```

`git status --short` не має надрукувати нічого. Файлу, який ви забули закомітити, у свіжій копії не буде, і ви помітите це зараз, а не
перед людьми.

## 4. Зламайте

**Зламайте головне правило.** Видаліть в `apply` всю частину `if let Some(old)` і запустіть тести:

```text
tests::a_thing_is_lent_once --- FAILED
```

Добре. Тепер зробіть так із кожним правилом власного проєкту. Якщо всі тести лишаються зеленими, у вас є правило, якого ніхто не стереже.

**Зробіть помилку зручною.** Комусь набридла помилка про пошкоджений файл, і він міняє останній рядок `load`:

```rust
Ok(serde_json::from_str(&text).unwrap_or_default())
```

У своїй теці `lent` позичте дві речі:

```bash
cargo run -q -- lent.json lend drill Ira
cargo run -q -- lent.json lend tent Oleh
```

Відріжте в редакторі кінець `lent.json` і позичте ще одну річ:

```bash
cargo run -q -- lent.json lend saw Ira
```

```text
saw is with Ira now
```

Зазирніть у файл: там лише пилка. Усе інше зникло, і програма була при цьому дуже привітна. **Проковтнута помилка нікуди не
зникає. Вона приходить пізніше й коштує дорожче.**

## Короткі правила

- Запишіть, чого програма *не* робитиме.
- Спершу один тонкий шлях із тестом, потім більше. Наприкінці кожного дня програма працює.
- На сирі дані дивляться в одному місці, а правила не знають ні файлів, ні термінала.
- Тест правила з'являється раніше за правило, і ви бачили його червоним.
- Ніколи не пишіть поверх даних, яких не змогли прочитати.

## 5. Ваша черга

### Розминка

Шість невеликих методів у [`code/src/lib.rs`](code/src/lib.rs), ядро списку завдань: додати, виконати, показати незавершені, у JSON, із
JSON, видалити.

```bash
cargo test -p capstone -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

### Виберіть ідею

Найкраще те, чим користувалися б ви самі. Якщо нічого не спадає на думку:

| Ідея | Три дії | Що спершу відкласти |
| --- | --- | --- |
| Звички | позначити сьогодні, показати тиждень, найдовша серія | нагадування |
| Спільні витрати | додати витрату, хто кому винен, розрахуватися | валюти |
| Рослини | додати з інтервалом, полити, які поливати сьогодні | фотографії |
| Тренажер слів | додати пару, спитати одну, показати найважчі | звук |
| Бронювання кімнати (вебсервіс) | забронювати, скасувати, вільні години дня | акаунти |

### Етапи

| № | Етап | Готово, коли |
| --- | --- | --- |
| 1 | Ідея | пів сторінки: для кого, три дії, чого програма **не** робитиме |
| 2 | Скелет | одна дія працює від початку до кінця, з тестом, у git |
| 3 | Ядро | працюють усі три дії, є тести на добрі й погані дані |
| 4 | Надійність | кожна помилка має повідомлення, дані переживають перезапуск, Clippy мовчить |
| 5 | Завершення | README написано, свіжий клон збирається і проходить тести |

Попросіть когось поділитися думкою після етапів 2 і 3, доки зміни ще дешеві.

### Вимоги

1. Власні типи для своєї теми, а не лише `String` і числа.
2. Дані ззовні (слова, файл або HTTP), і їх перевіряють.
3. Очікувані помилки — це `Result` зі зрозумілим повідомленням. Жодного `unwrap` на даних ззовні.
4. Правила відокремлені від введення й виведення.
5. Тести правил і щонайменше один тест цілого використання.
6. `cargo fmt --check`, `cargo clippy -- -D warnings` і `cargo test` проходять.
7. Дані зберігаються між запусками, якщо цього потребує ідея.
8. `README.md`: що програма робить, як її запустити, один приклад із виведенням.
9. Жодних секретів і даних справжніх людей: лише вигадані приклади.

### Покажіть її

Десять хвилин: проблема (1), програма наживо (4), її типи й частини (3), один хибний поворот і чого він вас навчив (2). Заздалегідь запишіть
короткий запуск, на випадок якщо наживо не вийде.

| Критерій | Бали | Усі, якщо |
| --- | --- | --- |
| Працює | 30 | головні дії працюють у свіжому клоні |
| Будова | 20 | власні типи, правила окремо від введення й виведення |
| Помилки й дані | 15 | на погані дані є зрозуміле повідомлення, ніщо не панікує |
| Тести | 20 | покрито правила й одне ціле використання, і тести легко читати |
| README і виступ | 15 | вони пояснюють що і чому |

## 6. Перевірте себе

Прочитайте свій код так, ніби він чужий, перш ніж це зроблять інші:

- Чи запустить програму нова людина, маючи лише README?
- Чи кажуть назви, чим є речі? Чи робить кожна функція щось одне?
- Чи не ховає якийсь `clone` або `unwrap` проблему?
- Що буде з порожніми даними, з дуже довгими, без файлу, під час другого запуску?
- Чи почервоніє тест, якщо зламати головне правило?
- Чи варта себе кожна залежність?
- Для вебсервісу: обмеження часу й розміру, перевірка працездатності, чиста зупинка (блок «Сервіс для реальних
  користувачів»).

## 7. Глибше

- Дві копії програми, запущені тієї самої миті, можуть перезаписати файл одна одній. Якщо у вас таке можливе, візьміть базу даних.
- Хочете, щоб програмою користувалися інші? Тоді далі блоки «Інструменти» й «Випуск без страху».
