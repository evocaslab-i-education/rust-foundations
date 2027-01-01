# Итоговый проект

> **Сначала нужно:** Экосистема, Идиомы и безопасность типов.

Пришло время собственной программы: от идеи до дня, когда вы покажете её другим. Шагов уже никто не подскажет, и именно
это самое трудное. Поэтому сначала посмотрите, как небольшой проект вырастает с нуля, а потом сделайте то же самое со
своим.

**Коротко:** сначала один тонкий путь через всю программу, с тестом. Потом действие за действием. Потом всё, что может
пойти не так.

**Новое здесь:** как уменьшить идею до посильной, «ходячий скелет», этапы, проверка собственного кода.

Наша оценка, ещё не измеренная: час на сборку в начале, десять на ваш собственный проект.

## 1. Запустите

Вы одалживаете людям свои вещи и забываете кому. Пример помнит:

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

## 2. Предскажите

1. Вы ещё раз пишете `back drill`. Что скажет программа?
2. Кто-то отрезал половину файла `lent.json`. Вы пишете `lend saw Ira`. Что должно произойти, а чего произойти не
   должно?

<details>
<summary>Ответы</summary>

1. `error: drill is not lent to anybody`.
2. Программа должна сказать, что файл повреждён, и не трогать его. Она не должна начать с пустого списка и записать его
   поверх старого. В части 4 вы увидите, как легко это случается.

</details>

Прежде чем идти дальше, удалите `lent.json`.

## 3. Соберите

`cargo new lent` и пять этапов. В вашем проекте будут те же пять.

### Шаг 1: идея на полстраницы

Ещё до кода запишите в `README.md` три вещи:

```markdown
Who has my things?

For: me. I lend tools to neighbours and forget to whom.
It can: lend a thing, take it back, list what is out.
It will not: send reminders, know dates, serve several users.
```

То есть: для кого программа, что она умеет и чего делать не будет. Последняя строка самая важная. Каждое «не будет» —
это сэкономленная неделя. Трёх действий достаточно. Если ваша идея звучит как «магазин с аккаунтами, оплатой и
приложением», возьмите один её уголок: список товаров на складе.

### Шаг 2: ходячий скелет

Теперь самая тонкая программа, которая проходит весь путь: от слов пользователя через правило к ответу. Одно действие, и
пока ничего не сохраняется:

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

Попробуйте: `cargo run -- lend drill Ira`. Программа не умеет почти ничего, но у неё уже та форма, которая будет у
готовой:

- **`parse`** превращает текст в `Request`. Только здесь смотрят на сырые данные.
- **`apply`** содержит правила. Она не читает файлов и ничего не печатает.
- **`run`** — одно целое использование. Она возвращает ответ, поэтому на него может взглянуть тест.
- **`main`** подключает всё это к настоящему терминалу.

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

Здесь сделайте первый коммит. С этого момента программа работает *каждый день* и каждый день умеет чуть больше.

`cargo new` уже сделал папку репозиторием Git, поэтому хватит двух команд:

```bash
git add .
git commit -m "The walking skeleton"
```

[Устройство программы](pictures.yaml#shape)

> Прежде чем строить мост через ручей, кладут одну доску с берега на берег и переходят по ней. Теперь вы знаете, что
> здесь можно перейти. Только потом очередь перил. Где сравнение не работает: доску в конце убирают. А скелет остаётся и
> становится программой.

### Шаг 3: ядро, действие за действием

`cargo add serde --features derive`, `cargo add serde_json thiserror`. Сначала растут типы. Они говорят, что вообще
есть, о чём можно попросить и в каких случаях программа отказывает:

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

`parse` проверяет то, что приходит снаружи. После неё пустых имён уже нет, и ни одно правило не должно спрашивать об
этом снова:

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

`run` пока остаётся маленькой и каждый раз начинает с пустого списка. `main` печатает ответ или ошибку:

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

Дальше правила, по одному. Возьмите такое: *вещь, которой нет дома, нельзя одолжить ещё раз*. Сначала напишите для него
тест. Тест скелета уберите, он вернётся на шаге 4.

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

А вот `apply`. Сначала пропустите часть `if let Some(old)`, запустите `cargo test` и посмотрите, как тест падает. Потом
допишите её:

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

Зачем столько хлопот? Тест, который вы никогда не видели красным, может и ничего не проверять. Компилятор предупреждает,
что `File` и `Damaged` нигде не создаются, а `fs` никто не использует: они ждут шага 4. Делайте коммит после каждого
действия, а не в конце.

### Шаг 4: надёжность

Программа должна помнить вещи между двумя запусками, а с файлами приходят неожиданности: файла ещё нет, он повреждён,
диск заполнен.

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

Обычный из этих случаев только один: нет файла при первом запуске. Все остальные — ошибки, и о них сообщают.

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

Почему бы не писать сразу в файл? Если программу остановят на полпути, останется полфайла. А так старый цел, пока новый
не готов.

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

Порядок важен: если правило отказывает, `?` выходит ещё до `save`, и файл остаётся, как был. `list` только читает: он
не создаёт файл и работает с файлом, который нельзя изменять.

Теперь возвращается тест целого использования. Он работает с настоящим файлом, и у каждого теста этот файл свой:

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

### Шаг 5: завершение

Допишите в `README.md`, как запустить программу, и один пример с выводом. А затем честная проверка: заработает ли она у
того, у кого есть только то, что лежит в git?

```bash
cargo fmt --check
cargo clippy -- -D warnings
git status --short
git clone . ../lent-fresh
cd ../lent-fresh
cargo test
```

`git status --short` не должен напечатать ничего. Файла, который вы забыли закоммитить, в свежей копии не будет, и вы
заметите это сейчас, а не перед людьми.

## 4. Сломайте

**Сломайте главное правило.** Удалите в `apply` всю часть `if let Some(old)` и запустите тесты:

```text
tests::a_thing_is_lent_once --- FAILED
```

Хорошо. Теперь сделайте так с каждым правилом собственного проекта. Если все тесты остаются зелёными, у вас есть
правило, которое никто не стережёт.

**Сделайте ошибку удобной.** Кому-то надоела ошибка о повреждённом файле, и он меняет последнюю строку `load`:

```rust
Ok(serde_json::from_str(&text).unwrap_or_default())
```

В своей папке `lent` одолжите две вещи:

```bash
cargo run -q -- lent.json lend drill Ira
cargo run -q -- lent.json lend tent Oleh
```

Отрежьте в редакторе конец `lent.json` и одолжите ещё одну вещь:

```bash
cargo run -q -- lent.json lend saw Ira
```

```text
saw is with Ira now
```

Загляните в файл: там только пила. Всё остальное исчезло, и программа была при этом очень приветлива. **Проглоченная
ошибка никуда не исчезает. Она приходит позже и стоит дороже.**

## Короткие правила

- Запишите, чего программа делать *не* будет.
- Сначала один тонкий путь с тестом, потом больше. В конце каждого дня программа работает.
- На сырые данные смотрят в одном месте, а правила не знают ни файлов, ни терминала.
- Тест правила появляется раньше правила, и вы видели его красным.
- Никогда не пишите поверх данных, которые не смогли прочитать.

## 5. Ваша очередь

### Разминка

Шесть небольших методов в [`code/src/lib.rs`](code/src/lib.rs), ядро списка дел: добавить, выполнить, показать
незавершённые, в JSON, из JSON, удалить.

```bash
cargo test -p capstone -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

### Выберите идею

Лучше всего то, чем пользовались бы вы сами. Если ничего не приходит в голову:

| Идея | Три действия | Что сначала отложить |
| --- | --- | --- |
| Привычки | отметить сегодня, показать неделю, самая длинная серия | напоминания |
| Общие расходы | добавить расход, кто кому должен, рассчитаться | валюты |
| Растения | добавить с интервалом, полить, какие поливать сегодня | фотографии |
| Тренажёр слов | добавить пару, спросить одну, показать самые трудные | звук |
| Бронирование комнаты (веб-сервис) | забронировать, отменить, свободные часы дня | аккаунты |

### Этапы

| № | Этап | Готово, когда |
| --- | --- | --- |
| 1 | Идея | полстраницы: для кого, три действия, чего программа делать **не** будет |
| 2 | Скелет | одно действие работает от начала до конца, с тестом, в git |
| 3 | Ядро | работают все три действия, есть тесты на хорошие и плохие данные |
| 4 | Надёжность | у каждой ошибки есть сообщение, данные переживают перезапуск, Clippy молчит |
| 5 | Завершение | README написан, свежий клон собирается и проходит тесты |

Попросите кого-нибудь поделиться мнением после этапов 2 и 3, пока изменения ещё дёшевы.

### Требования

1. Собственные типы для своей темы, а не только `String` и числа.
2. Данные снаружи (слова, файл или HTTP), и их проверяют.
3. Ожидаемые ошибки — это `Result` с понятным сообщением. Никакого `unwrap` на данных снаружи.
4. Правила отделены от ввода и вывода.
5. Тесты правил и хотя бы один тест целого использования.
6. `cargo fmt --check`, `cargo clippy -- -D warnings` и `cargo test` проходят.
7. Данные сохраняются между запусками, если этого требует идея.
8. `README.md`: что программа делает, как её запустить, один пример с выводом.
9. Никаких секретов и данных настоящих людей: только выдуманные примеры.

### Покажите её

Десять минут: проблема (1), программа вживую (4), её типы и части (3), один неверный поворот и чему он вас научил (2).
Заранее запишите короткий запуск, на случай если вживую не получится.

| Критерий | Баллы | Все, если |
| --- | --- | --- |
| Работает | 30 | главные действия работают в свежем клоне |
| Устройство | 20 | собственные типы, правила отдельно от ввода и вывода |
| Ошибки и данные | 15 | на плохие данные есть понятное сообщение, ничто не паникует |
| Тесты | 20 | покрыты правила и одно целое использование, и тесты легко читать |
| README и выступление | 15 | они объясняют что и почему |

## 6. Проверьте себя

Прочитайте свой код так, словно он чужой, прежде чем это сделают другие:

- Запустит ли программу новый человек, у которого есть только README?
- Говорят ли имена, чем являются вещи? Делает ли каждая функция что-то одно?
- Не прячет ли какой-нибудь `clone` или `unwrap` проблему?
- Что будет с пустыми данными, с очень длинными, без файла, при втором запуске?
- Покраснеет ли тест, если сломать главное правило?
- Стоит ли себя каждая зависимость?
- Для веб-сервиса: ограничения времени и размера, проверка работоспособности, чистая остановка (блок «Сервис для
  реальных пользователей»).

## 7. Глубже

- Две копии программы, запущенные в один и тот же момент, могут перезаписать файл друг другу. Если у вас такое возможно,
  возьмите базу данных.
- Хотите, чтобы программой пользовались другие? Тогда дальше блоки «Инструменты» и «Выпуск без страха».
