# Володіння: глибше

> **Спочатку потрібно:** [Трейти й типи](../traits/uk.md).

Один власник, а інші можуть позичати: цього досить для більшості програм. Але часом структура має тримати позичений текст. А часом
власників справді двоє, як-от у ціни, однакової для всіх квартир будинку. Цей блок — про такі випадки.

**Коротко:** час життя, наприклад `'t`, каже, *звідки* щось позичено. `Cow` позичає, доки може. `Rc` дає значенню кількох власників, а
комірка дозволяє їм його змінювати.

**Нове тут:** часи життя у структурах і функціях, `Cow`, `Rc`, `Cell`, `RefCell`.

## 1. Запустіть

```bash
cargo run -p ownership-deep -- blocks/ownership-deep/code/data/used.txt
```

```text
2026-01-18: 62 units (borrowed)
2026-02-01: 68 units (a new text)
2026-02-15: 55 units (borrowed)
2026-03-01: 52 units (a new text)
most: 68 units, up to 2026-02-01
owners of the price: 3
flat 1: 6162 cents
flat 2: 2600 cents
flat 1: 7110 cents
flat 2: 3000 cents
```

Зазирніть і у файл `used.txt`. Два з чотирьох днів записано з крапками.

## 2. Передбачте

1. Із файлу прочитано чотири дні. Скільки нових текстів створює для них програма?
2. Після перших двох сум ціна змінюється, один раз, із 26 на 30. Квартир ніхто не чіпає. Чому обидві платять більше?
3. Квартир дві. Чому ж власників у ціни троє?

<details>
<summary>Відповіді</summary>

1. Два. Дні, записані правильно, не копіюються: програма показує на місце в тексті, де вони стоять.
2. В обох квартир *та сама* ціна, а не дві копії.
3. Її тримає ще й функція, яка цю ціну створила.

</details>

## 3. Зберіть

Створіть невеликий пакет: `cargo new house`.

### Крок 1: структура, яка позичає

```rust
/// One line of the file. The day is not copied: it is a piece of the text of the file.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry<'t> {
    day: &'t str,
    units: u32,
}
```

`day` — це не `String`, а шматок тексту файлу. Так дешево, але є умова: текст має жити щонайменше стільки ж, скільки й запис. Саме це
каже `'t`. Читайте `Entry<'t>` як «запис, який позичає з якогось тексту, а час, доки той текст існує, ми звемо `'t`».

```rust
/// All lines that are an entry.
fn entries(text: &str) -> Vec<Entry<'_>> {
    text.lines()
        .filter_map(|line| {
            let (day, units) = line.split_once(' ')?;
            let units = units.parse().ok()?;
            Some(Entry { day, units })
        })
        .collect()
}
```

`Entry<'_>` означає: тут усередині є позика, а звідки вона, компілятор бачить сам. Вона може бути лише з `text`, бо інших посилань немає.

**Час життя нікому не подовжує життя.** Він лише описує те, що є, а компілятор перевіряє, чи це правда.

### Крок 2: функція з двома позиками

```rust
/// The entry with more units, the first one if both have the same.
fn higher<'t>(left: Entry<'t>, right: Entry<'t>) -> Entry<'t> {
    if right.units > left.units {
        right
    } else {
        left
    }
}
```

Тепер компілятор не вгадає: результат позичено з `left` чи з `right`? Написавши `'t` у всіх трьох місцях, ви кажете: «з одного із двох, тож
обидва тексти мають існувати, доки користуються результатом».

Коли часи життя можна не писати? Якщо серед аргументів одне посилання, результат позичено з нього. У методі з `&self` — із `self`. В усіх
інших випадках компілятор спитає.

### Крок 3: копіюйте, лише коли мусите

```rust
use std::borrow::Cow;

/// `2026.02.01` becomes `2026-02-01`; what is right already stays as it is.
fn tidy(day: &str) -> Cow<'_, str> {
    if day.contains('.') {
        Cow::Owned(day.replace('.', "-"))
    } else {
        Cow::Borrowed(day)
    }
}
```

`Cow` — це скорочення від *clone on write*, «копія під час зміни». Це enum із двома варіантами: `Borrowed` показує на старий текст, `Owned`
тримає новий. Користуватися обома можна як `&str`. Функція з результатом `String` мусила б копіювати кожен день, навіть правильний.

### Крок 4: одна ціна, кілька власників

```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The price and the notice board belong to the whole house, so every flat owns them too.
struct Flat {
    name: String,
    units: u32,
    cents: Rc<Cell<u32>>,
    board: Rc<RefCell<Vec<String>>>,
}
```

- **`Rc`** (*reference counted*) рахує власників. `Rc::clone(&cents)` не копіює ціну, а лише додає до лічильника одиницю. Коли зникає
  останній власник, зникає і значення.
- Коли власників кілька, просто так змінити значення не може ніхто: раптом саме зараз його читає інший. **Комірка** все-таки це
  дозволяє.
- **`Cell`** — для малих значень із `Copy`: `get` дістає копію, `set` кладе нове значення. Посилання на те, що всередині, вона не дає ніколи,
  тож нічого поганого статися не може.
- **`RefCell`** — для всього іншого, тут для `Vec`. Вона дає посилання через `borrow()` і `borrow_mut()` та перевіряє знайоме вам правило:
  багато читачів *або* один письменник. Але робить це, коли програма вже працює.

```rust
impl Flat {
    fn cost(&self) -> u32 {
        self.units * self.cents.get()
    }

    /// `self` is only borrowed for reading, and still the board gets a new line.
    fn write_on_board(&self) {
        let line = format!("{}: {} cents", self.name, self.cost());
        self.board.borrow_mut().push(line);
    }
}
```

`write_on_board` бере лише `&self`. Для цього комірки й існують.

```rust
fn show_house(units: u32) {
    let cents = Rc::new(Cell::new(26));
    let board = Rc::new(RefCell::new(Vec::new()));
    let flat = |name: &str, units| Flat {
        name: name.to_string(),
        units,
        cents: Rc::clone(&cents),
        board: Rc::clone(&board),
    };
    let flats = [flat("flat 1", units), flat("flat 2", 100)];
    println!("owners of the price: {}", Rc::strong_count(&cents));

    flats.iter().for_each(Flat::write_on_board);
    cents.set(30);
    flats.iter().for_each(Flat::write_on_board);
    for line in board.borrow().iter() {
        println!("{line}");
    }
}
```

[Яка обгортка для якого випадку](pictures.yaml#smart-pointers)

> У будинку спільна пральня. Ключ має кожен, і закриють її, лише коли виїде останній мешканець: це `Rc`. На дверях висить список: хто пере,
> той записується, а решта чекає: це `RefCell`. Гостьова картка діє, лише доки господар тут живе: це час життя. Де порівняння не
> працює: біля `RefCell` ніхто не чекає. Якщо прийти невчасно, програма панікує.

## 4. Зламайте

**Забудьте сказати, звідки позичено.** Напишіть `fn higher(left: Entry<'_>, right: Entry<'_>) -> Entry<'_>`:

```text
error[E0106]: missing lifetime specifier
   = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `left` or `right`
```

**Відпустіть текст зарано.** Ви хочете функцію, яка читає файл і повертає записи:

```rust
fn load(path: &str) -> Vec<Entry<'_>> {
    let text = fs::read_to_string(path).unwrap_or_default();
    entries(&text)
}
```

```text
error[E0515]: cannot return value referencing local variable `text`
```

`text` належить `load` і зникає разом із нею. Жоден час життя тут не зарадить. Або текст тримає той, хто викликає, як `main` у цій програмі,
або записи самі володіють днями: `day: String`. Друге — не поразка. Часто це простіший шлях.

**Пишіть двічі водночас.** У `write_on_board` візьміть дошку й, не відпускаючи, щось у неї спитайте:

```rust
let mut board = self.board.borrow_mut();
let lines = self.board.borrow().len();
```

Це компілюється. А потім:

```text
RefCell already mutably borrowed
```

Перевірку ви перенесли з компілятора в роботу програми. Тож тримайте `borrow_mut()` якнайкоротше, найкраще в межах одного рядка.

## Короткі правила

- Спершу спробуйте без цього: один власник, короткі позики й `clone` там, де він не шкодить.
- Структура з часом життя годиться для чогось недовгого, наприклад для рядків тексту, який ви саме читаєте. Те, що лишається надовго, хай
  володіє своїми даними.
- `Cow` там, де більшість значень лишаються без змін.
- `Rc` для кількох власників в одному потоці, `Arc` для кількох потоків.
- `Cell` для малих значень, `RefCell` для решти, а позика з неї лише на мить.
- `RefCell` не переходить між потоками. Там беруть замок, наприклад `Mutex`.

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): довший із двох текстів, `Cow`, число, яке має вміститися, журнал за `&self`,
ланцюжок із `Box`, слова, які переживуть свого читача, і будинок з однією ціною.

```bash
cargo test -p ownership-deep -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- **`Box<T>`** — один власник значення в купі. Він потрібен, коли тип містить сам себе, як у задачі 5: без `Box` компілятор не знав би,
  якого він розміру (E0072).
- **`as` обрізає мовчки.** `256_i64 as u8` — це 0. А `u8::try_from(256_i64)` дає помилку. Для власних типів реалізують `TryFrom` або
  `From`, якщо перетворення вдається завжди.
- **`'static`** означає «існує до кінця програми», як текст, записаний у коді в лапках.
- **Кільця.** Два значення, які тримають одне одного через `Rc`, не звільняться ніколи. `Weak` — це `Rc`, який не рахується власником.
- **`Pin`** обіцяє, що значення більше не переміщуватимуть у пам'яті. Він потрібен, коли пишуть futures вручну, а так майже ніколи.
