# Ідіоми: глибше

> **Спочатку потрібно:** [Ідіоми та безпека типів](../idioms/uk.md).

Досі ваші функції викликали тільки ви. Тепер це робитимуть інші: колега або програма, якої ви ніколи не бачили. Ваших
коментарів вони не читають. Тож те, чого робити не можна, має бути неможливим, а потрібне — легко знаходитися.

**Коротко:** запишіть порядок кроків у типи, сховайте необов'язкові налаштування за будівником і обіцяйте іншим якомога
менше.

**Нове тут:** стан як параметр типу (**typestate**), **будівник** (builder), `mem::take`, `impl Trait` у параметрах і
результатах, `#[non_exhaustive]`, запечатані трейти.

## 1. Запустіть

Невелика програма бере показники з іншого місця, перевіряє їх і друкує сторінками по два рядки:

```bash
cargo run -p idioms-deep
```

```text
Hall, page 1
2026-05-08   12 kWh
2026-05-15   19 kWh
Hall, page 2
2026-05-22    8 kWh
```

## 2. Передбачте

У `main` чотири записи, а надруковано лише три рядки. Прочитайте `main` у [`code/src/main.rs`](code/src/main.rs) і дайте
відповідь, перш ніж пробувати:

1. Що станеться, якщо викликати `import.uses()` без `check()` перед цим: паніка, хибне число чи щось інше?
2. Що надрукує програма, якщо значення третього запису буде 111?

<details>
<summary>Відповіді</summary>

1. Щось інше: програма не скомпілюється. Неперевірений імпорт не має методу `uses`.
2. `the value of 2026-05-15 is smaller than the one before`

</details>

## 3. Зберіть

Пишіть програму в новому пакеті: `cargo new pages`.

### Крок 1: стан, про який знає компілятор

Записи приходять з іншої програми, тож хтось має їх перевірити до використання. Стан міг би зберігати `enum`, але тоді
`uses` мусила б щоразу про нього питати. Тут стан стає частиною **типу**:

```rust
use std::marker::PhantomData;

/// Nobody has looked at the rows yet.
struct Raw;
/// No value is smaller than the one before it.
struct Checked;

/// Rows from another program. The state is a part of the type.
struct Import<State> {
    rows: Vec<(String, u32)>,
    state: PhantomData<State>,
}

impl Import<Raw> {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            state: PhantomData,
        }
    }

    fn row(mut self, day: impl Into<String>, value: u32) -> Self {
        self.rows.push((day.into(), value));
        self
    }

    /// The only way to a checked import. On an error the day of the bad row comes back.
    fn check(self) -> Result<Import<Checked>, String> {
        for pair in self.rows.windows(2) {
            if pair[1].1 < pair[0].1 {
                return Err(pair[1].0.clone());
            }
        }
        Ok(Import {
            rows: self.rows,
            state: PhantomData,
        })
    }
}
```

- `Import<Raw>` і `Import<Checked>` — два різні типи. У кожного свій `impl`, а отже, і свої методи.
- `PhantomData<State>` — поле без жодного розміру. Воно тут тому, що Rust вимагає використати кожен параметр типу.
- `check` бере `self`, а не `&self`. Після неї неперевіреного імпорту вже немає, і додати до нього запис ніхто не зможе.

Це називають **typestate**, «стан у типі». Беріть його для кількох сталих кроків у сталому порядку. Якщо ж стан стає
відомим лише під час роботи, як-от «оплачено» чи «скасовано» з файлу, правильний вибір — `enum`.

> В аеропорту на стійці вам дають посадковий талон, і лише з ним пускають до виходу. Біля виходу вашу валізу вже ніхто не
> зважує. Де порівняння не працює: контролер біля виходу дивиться на кожен талон. Компілятор дивиться один раз, під час
> збирання, а в готовій програмі немає вже ні контролера, ні талона.

### Крок 2: `impl Trait` у результаті

Що можна робити з перевіреним імпортом?

```rust
impl Import<Checked> {
    /// The units of each period. The subtraction cannot fail: the rows are checked.
    fn uses(&self) -> impl Iterator<Item = (&str, u32)> {
        self.rows
            .windows(2)
            .map(|pair| (pair[1].0.as_str(), pair[1].1 - pair[0].1))
    }
}
```

Справжній тип цього результату довгий і містить замикання, яке не має назви. `impl Iterator<...>` каже: «один певний тип,
вам досить знати, що це ітератор». `Vec` не створюється, а начинку можна згодом змінити, і ніхто не помітить.

У **параметрі** `impl Trait` означає протилежне: тут тип обирає той, хто викликає. Тому `row` приймає і `"a"`, і `String`.
Просте правило: **приймайте широко, повертайте конкретне.**

### Крок 3: будівник для налаштувань

Заголовок, ширина, позначка: три налаштування, і більшість захоче змінити лише одне. `Style::new("Hall", 5, "kWh")` не
каже, що таке 5. Будівник каже:

```rust
/// How the lines look.
#[derive(Debug, PartialEq)]
struct Style {
    title: String,
    width: usize,
    sign: String,
}

/// Collects the settings of a [`Style`]. What nobody sets gets a default.
#[derive(Default)]
#[must_use = "a builder does nothing before `build`"]
struct StyleBuilder {
    title: Option<String>,
    width: Option<usize>,
    sign: Option<String>,
}

impl StyleBuilder {
    fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    fn width(mut self, width: usize) -> Self {
        self.width = Some(width);
        self
    }

    fn sign(mut self, sign: impl Into<String>) -> Self {
        self.sign = Some(sign.into());
        self
    }

    /// `None` when a line would have no room.
    fn build(self) -> Option<Style> {
        let width = self.width.unwrap_or(8);
        if width == 0 {
            return None;
        }
        Some(Style {
            title: self.title.unwrap_or_else(|| "Import".to_string()),
            width,
            sign: self.sign.unwrap_or_else(|| "units".to_string()),
        })
    }
}
```

Кожен метод забирає будівника й повертає його, тож виклики шикуються в ланцюжок. `Option` пам'ятає, чи значення хтось
задав. `build` — це край: тут усе перевіряється один раз. Якщо ж усі поля однаково обов'язкові, обійдіться без будівника й
напишіть структуру з назвами полів.

### Крок 4: забрати значення з-під `&mut self`

Пейджер збирає рядки. Коли сторінка повна, він віддає її й починає порожню:

```rust
use std::mem;

/// Collects lines and hands them out as full pages.
struct Pager {
    size: usize,
    lines: Vec<String>,
}

impl Pager {
    /// The page, if this line filled it.
    fn add(&mut self, line: String) -> Option<Vec<String>> {
        self.lines.push(line);
        (self.lines.len() >= self.size).then(|| mem::take(&mut self.lines))
    }

    /// All full pages of `lines`, and the last one even if it is not full.
    fn pages(mut self, lines: impl IntoIterator<Item = String>) -> Vec<Vec<String>> {
        let mut pages = Vec::new();
        for line in lines {
            pages.extend(self.add(line));
        }
        if !self.lines.is_empty() {
            pages.push(self.lines);
        }
        pages
    }
}
```

`add` лише позичила пейджер. Якби вона забрала `lines`, на їхньому місці лишилася б діра, а цього компілятор не дозволяє.
`mem::take` забирає значення й кладе на його місце порожнє. Нічого не клонується.

| Що треба лишити | Що взяти |
| --- | --- |
| порожнє значення (`Default`) | `mem::take(&mut self.lines)` |
| значення, яке ви дасте | `mem::replace(&mut self.name, new_name)` |
| `None` в `Option` | `self.slot.take()` |

Це працює і для всього значення: `mem::replace(self, ...)` — звичний спосіб перетворити один варіант `enum` на інший і
зберегти його дані.

`main` складає частини докупи; скопіюйте її з [`code/src/main.rs`](code/src/main.rs), а поки що напишіть `.sign("kWh")`.

## 4. Зламайте

По одному, і щоразу повертайте як було:

| Зміна | Що каже компілятор |
| --- | --- |
| видаліть `match` із `import.check()` | E0599, ``no method named `uses` found for struct `Import<Raw>` `` |
| викличте `import.row("x", 1);` після `match` із `import.check()` | E0599, ``no method named `row` found for struct `Import<Checked>` `` |
| в `add` напишіть `self.lines` замість `mem::take(&mut self.lines)` | E0507, ``cannot move out of `self.lines` `` |
| окремий рядок `StyleBuilder::default().width(3);` | попередження: ``unused `StyleBuilder` that must be used`` |

У другому випадку `let import = ...` затіняє стару змінну типом `Import<Checked>`; якщо дати перевіреній інше ім'я,
`import.row("x", 1)` усе одно впаде з E0382 (``use of moved value: `import` ``). У третьому випадку компілятор радить
`clone`. Це скомпілювалося б, але старі рядки лишилися б у пейджері, і кожна сторінка повторювала б їх.

## 5. Коли на вашій бібліотеці будують інші

Усе, що в бібліотеці `pub`, — це обіцянка: зміните щось, і чужі програми перестануть компілюватися. Два інструменти
роблять обіцянку меншою. Обидва лежать у [`code/src/utility.rs`](code/src/utility.rs), який належить бібліотеці; `main.rs` —
це інший крейт, і він користується нею ззовні.

```rust
/// What comes through the pipe or the wire. More kinds may follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Utility {
    Electricity,
    Water,
    Gas,
}
```

`#[non_exhaustive]` каже: «колись їх може стати більше». Тоді інші крейти мусять мати в кожному `match` гілку `_`, хоча всі
три варіанти названо (без неї: E0004, ``pattern `_` not covered``). Тож ви зможете додати `Heat`, нікому нічого не
зламавши. У вашому власному крейті нічого не змінюється, і там ви й далі хочете, щоб компілятор показав кожне забуте місце.

```rust
mod private {
    pub trait Sealed {}
}

/// A model of a meter. Others may use this trait, but not implement it.
pub trait Model: private::Sealed {
    fn utility(&self) -> Utility;
}
```

Хто реалізує `Model`, мусить реалізувати й `Sealed`, а до нього ззовні ніхто не дістанеться: модуль `private` не має `pub`.
Спроба закінчиться E0277. Це **запечатаний трейт** (sealed trait). Оскільки ви знаєте всі реалізації, згодом можна додати до
нього метод.

## Короткі правила

- Кілька кроків у сталому порядку: typestate. Стан, відомий лише під час роботи: enum.
- Багато необов'язкових налаштувань: будівник із `#[must_use]`. Самі обов'язкові поля: звичайна структура.
- Перш ніж писати `clone` через `&mut self`, спробуйте `mem::take`.
- Приймайте `impl Into<String>` чи `impl IntoIterator` там, де в тих, хто викликає, справді різні речі. Деінде звичайний тип
  легше читати, і помилки з ним коротші.
- Дві гілки, які повертають різні ітератори, не вміщаються в один `impl Iterator` (E0308). Візьміть
  `Box<dyn Iterator<Item = ...>>`.
- Жоден із цих прийомів не безкоштовний. У програмі, якою користуєтеся лише ви, часто не потрібен жоден.

## 6. Ваша черга

Шість задач у [`code/src/lib.rs`](code/src/lib.rs): допис, який можна опублікувати лише раз, запит із будівником, буфер,
завдання з кроками й функція, яка приймає списки різних видів.

```bash
cargo test -p idioms-deep -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 7. Перевірте себе

[Самоперевірка](self-check.uk.md).
