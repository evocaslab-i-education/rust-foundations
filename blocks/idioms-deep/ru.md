# Идиомы: глубже

> **Сначала нужно:** Идиомы и безопасность типов.

До сих пор ваши функции вызывали только вы. Теперь это будут делать другие: коллега или программа, которой вы никогда не
видели. Ваших комментариев они не читают. Поэтому то, чего делать нельзя, должно быть невозможным, а нужное должно легко
находиться.

**Коротко:** запишите порядок шагов в типы, спрячьте необязательные настройки за строителем и обещайте другим как можно
меньше.

**Новое здесь:** состояние как параметр типа (**typestate**), **строитель** (builder), `mem::take`, `impl Trait` в
параметрах и результатах, `#[non_exhaustive]`, запечатанные трейты.

## 1. Запустите

Небольшая программа берёт показания из другого места, проверяет их и печатает страницами по две строки:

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

## 2. Предскажите

В `main` четыре записи, а напечатаны только три строки. Прочитайте `main` в [`code/src/main.rs`](code/src/main.rs) и
ответьте, прежде чем пробовать:

1. Что случится, если вызвать `import.uses()` без `check()` перед этим: паника, неверное число или что-то ещё?
2. Что напечатает программа, если значение третьей записи будет 111?

<details>
<summary>Ответы</summary>

1. Что-то ещё: программа не скомпилируется. У непроверенного импорта нет метода `uses`.
2. `the value of 2026-05-15 is smaller than the one before`

</details>

## 3. Соберите

Пишите программу в новом пакете: `cargo new pages`.

### Шаг 1: состояние, о котором знает компилятор

Записи приходят из другой программы, поэтому кто-то должен проверить их до использования. Состояние мог бы хранить
`enum`, но тогда `uses` пришлось бы каждый раз о нём спрашивать. Здесь состояние становится частью **типа**:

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

- `Import<Raw>` и `Import<Checked>` — два разных типа. У каждого свой `impl`, а значит, и свои методы.
- `PhantomData<State>` — поле без всякого размера. Оно здесь потому, что Rust требует использовать каждый параметр типа.
- `check` берёт `self`, а не `&self`. После неё непроверенного импорта уже нет, и добавить в него запись никто не
  сможет.

Это называют **typestate**, «состояние в типе». Берите его для нескольких постоянных шагов в постоянном порядке. Если же
состояние становится известно только во время работы, например «оплачено» или «отменено» из файла, правильный выбор —
`enum`.

> В аэропорту на стойке вам дают посадочный талон, и только с ним пускают к выходу. У выхода ваш чемодан уже никто не
> взвешивает. Где сравнение не работает: контролёр у выхода смотрит на каждый талон. Компилятор смотрит один раз, во
> время сборки, а в готовой программе нет уже ни контролёра, ни талона.

### Шаг 2: `impl Trait` в результате

Что можно делать с проверенным импортом?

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

Настоящий тип этого результата длинный и содержит замыкание, у которого нет имени. `impl Iterator<...>` говорит: «один
определённый тип, вам достаточно знать, что это итератор». `Vec` не создаётся, а начинку можно потом изменить, и никто
не заметит.

В **параметре** `impl Trait` означает противоположное: здесь тип выбирает вызывающий. Поэтому `row` принимает и `"a"`, и
`String`. Простое правило: **принимайте широко, возвращайте конкретное.**

### Шаг 3: строитель для настроек

Заголовок, ширина, обозначение: три настройки, и большинство захочет изменить только одну.
`Style::new("Hall", 5, "kWh")` не говорит, что такое 5. Строитель говорит:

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

Каждый метод забирает строителя и возвращает его, поэтому вызовы выстраиваются в цепочку. `Option` помнит, задал ли
кто-то значение. `build` — это край: здесь всё проверяется один раз. Если же все поля всё равно обязательны, обойдитесь
без строителя и напишите структуру с именами полей.

### Шаг 4: забрать значение из-под `&mut self`

Пейджер собирает строки. Когда страница полна, он отдаёт её и начинает пустую:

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

`add` только заимствовала пейджер. Если бы она забрала `lines`, на их месте осталась бы дыра, а этого компилятор не
разрешает. `mem::take` забирает значение и кладёт на его место пустое. Ничего не клонируется.

| Что нужно оставить | Что взять |
| --- | --- |
| пустое значение (`Default`) | `mem::take(&mut self.lines)` |
| значение, которое вы дадите | `mem::replace(&mut self.name, new_name)` |
| `None` в `Option` | `self.slot.take()` |

Это работает и для всего значения: `mem::replace(self, ...)` — обычный способ превратить один вариант `enum` в другой и
сохранить его данные.

`main` складывает части вместе; скопируйте её из [`code/src/main.rs`](code/src/main.rs), а пока напишите `.sign("kWh")`.

## 4. Сломайте

По одному, и каждый раз возвращайте как было:

| Изменение | Что говорит компилятор |
| --- | --- |
| удалите `match` с `import.check()` | E0599, ``no method named `uses` found for struct `Import<Raw>` `` |
| вызовите `import.row("x", 1);` после `match` с `import.check()` | E0599, ``no method named `row` found for struct `Import<Checked>` `` |
| в `add` напишите `self.lines` вместо `mem::take(&mut self.lines)` | E0507, ``cannot move out of `self.lines` `` |
| отдельная строка `StyleBuilder::default().width(3);` | предупреждение: ``unused `StyleBuilder` that must be used`` |

Во втором случае `let import = ...` затеняет старую переменную типом `Import<Checked>`; если дать проверенной другое имя,
`import.row("x", 1)` всё равно упадёт с E0382 (``use of moved value: `import` ``). В третьем случае компилятор советует
`clone`. Это скомпилировалось бы, но старые строки остались бы в пейджере, и каждая страница повторяла бы их.

## 5. Когда на вашей библиотеке строят другие

Всё, что в библиотеке `pub`, — это обещание: измените что-то, и чужие программы перестанут компилироваться. Два
инструмента делают обещание меньше. Оба лежат в [`code/src/utility.rs`](code/src/utility.rs), который принадлежит
библиотеке; `main.rs` — это другой крейт, и он пользуется ей снаружи.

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

`#[non_exhaustive]` говорит: «когда-нибудь их может стать больше». Тогда другие крейты должны иметь в каждом `match`
ветку `_`, хотя все три варианта названы (без неё: E0004, ``pattern `_` not covered``). Так вы сможете добавить `Heat`,
никому ничего не сломав. В вашем собственном крейте ничего не меняется, и там вы по-прежнему хотите, чтобы компилятор
показал каждое забытое место.

```rust
mod private {
    pub trait Sealed {}
}

/// A model of a meter. Others may use this trait, but not implement it.
pub trait Model: private::Sealed {
    fn utility(&self) -> Utility;
}
```

Кто реализует `Model`, должен реализовать и `Sealed`, а до него снаружи никто не доберётся: у модуля `private` нет
`pub`. Попытка закончится E0277. Это **запечатанный трейт** (sealed trait). Поскольку вы знаете все реализации, позже к
нему можно добавить метод.

## Короткие правила

- Несколько шагов в постоянном порядке: typestate. Состояние, известное только во время работы: enum.
- Много необязательных настроек: строитель с `#[must_use]`. Только обязательные поля: обычная структура.
- Прежде чем писать `clone` из-за `&mut self`, попробуйте `mem::take`.
- Принимайте `impl Into<String>` или `impl IntoIterator` там, где у вызывающих действительно разные вещи. В остальных
  местах обычный тип легче читать, и ошибки с ним короче.
- Две ветки, которые возвращают разные итераторы, не помещаются в один `impl Iterator` (E0308). Возьмите
  `Box<dyn Iterator<Item = ...>>`.
- Ни один из этих приёмов не бесплатен. В программе, которой пользуетесь только вы, часто не нужен ни один.

## 6. Ваша очередь

Шесть задач в [`code/src/lib.rs`](code/src/lib.rs): пост, который можно опубликовать только один раз, запрос
со строителем, буфер, задание с шагами и функция, которая принимает списки разных видов.

```bash
cargo test -p idioms-deep -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 7. Проверьте себя

[Самопроверка](self-check.ru.md).
