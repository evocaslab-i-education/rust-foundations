# Ітератори та замикання

> **Спочатку потрібно:** [Трейти й типи](../traits/uk.md).

Три функції програми проходять по періодах, і кожна повторює той самий цикл. А тут з'являється четверте бажання:
скільки одиниць пішло за кожен місяць? Цього разу ви напишете цей прохід один раз, а решта стане короткою.

**Коротко:** **ітератор** видає значення по одному. Ви складаєте ланцюжок із маленьких кроків (ці лишити, ті змінити,
усе додати), а останній крок протягує крізь нього значення.

**Нове тут:** замикання як аргументи, `iter`, `filter_map`, `map`, `sum`, `collect`, таблиці з ключем (`BTreeMap`),
сортування за ключем.

## 1. Запустіть

У теці курсу:

```bash
cargo run -p iterators -- blocks/iterators/code/data/readings.txt months
```

```text
2026-01: 62
2026-02: 123
2026-03: 131
2026-04: 33
most in: 2026-03, 2026-02
```

Період зараховано до того місяця, у якому він **закінчився**.

## 2. Передбачте

Ця програма обходиться без лічильника. Що вона надрукує і в якому порядку? Запишіть кожен рядок, а тоді запустіть її в
новому пакеті або на [play.rust-lang.org](https://play.rust-lang.org).

```rust
fn main() {
    let numbers = [1, 2, 3];
    let doubled = numbers.iter().map(|number| {
        println!("doubling {number}");
        number * 2
    });
    println!("start");
    for value in doubled {
        println!("{value}");
        if value == 4 {
            break;
        }
    }
}
```

<details>
<summary>Що вона друкує і чому</summary>

```text
start
doubling 1
2
doubling 2
4
```

Сам по собі `map` нічого не робить: він лише запам'ятовує, що треба зробити. Кожен оберт `for` просить **одне**
значення, і аж тоді спрацьовує замикання. Після `break` ніхто вже не просить, тому 3 так і не подвоїлося. Ітератори **ліниві**
(lazy).

</details>

## 3. Зберіть

Далі у своєму пакеті `meterbook`. Повна програма кожного кроку лежить у [`code/examples`](code/examples), а останнього:
у [`code/src`](code/src/main.rs). Скопіюйте новий, довший [`readings.txt`](code/data/readings.txt) поверх старого.
`price.rs` не змінюється.

Те, що у вас уже є, треба **замінити**, а нове додати.

### Крок 1: один прохід для всіх

`total`, `print_cost` і `highest` проходять по `readings.windows(2)`, питають `use_between` і пропускають усе, що не
`Units`. Напишіть цю частину один раз:

```rust
/// The units of each period and the day that ends it. Periods without units are left out.
fn uses(readings: &[Reading]) -> Vec<(&str, u32)> {
    readings
        .windows(2)
        .filter_map(|pair| match use_between(&pair[0], &pair[1]) {
            Use::Units(units) => Some((pair[1].day.as_str(), units)),
            Use::NewMeter | Use::WentDown => None,
        })
        .collect()
}
```

Читайте ланцюжок згори вниз:

- `windows(2)` — це вже ітератор: він видає кожну пару сусідів.
- `filter_map` викликає замикання для кожної пари. `Some(value)` іде далі, `None` відкидається.
- `collect()` витягує всі значення і складає їх у колекцію. У яку саме? Це каже тип результату: у `Vec`.

Замикання (closure) — це маленька функція між рисками, знайома вам із `map_err`: `|pair|` — її параметр, а вираз далі —
її результат. Тут цей вираз — цілий `match`.

Дві функції стають коротшими:

```rust
fn total(readings: &[Reading], price: &dyn Price) -> Money {
    let cents = uses(readings)
        .iter()
        .map(|(_, units)| price.cost(*units).0)
        .sum();
    Money(cents)
}

fn print_cost(readings: &[Reading], price: &dyn Price) {
    println!("{}", price.label());
    for (day, units) in uses(readings) {
        println!("{day}: {}", price.line(units));
    }
    println!("total: {}", total(readings, price));
}
```

- `iter()` дає посилання на кожен елемент, тож `units` має тип `&u32`, а `*units` — це саме число.
- `map` перетворює кожне значення на інше, тут пару на копійки. `sum` усе додає.
- Замикання користується `price`, хоча це не його параметр. Замиканню доступні змінні довкола нього, а звичайній `fn`
  ні.

Програма має друкувати те саме, що й раніше:

```bash
cargo run -- readings.txt cost 26
cargo test
```

Останній рядок першої команди: `total: 90.74`.

### Крок 2: зібрати з помилками, зібрати в текст

`parse_text` нарощує `Vec` через `push` і зупиняється на першому поганому рядку. `collect` теж так уміє:

```rust
/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| parse_line(line).map_err(|error| AppError::Line(index + 1, error)))
        .collect()
}
```

Кожен крок дає `Result<Reading, AppError>`, а функція повертає **один** `Result` із цілим списком усередині. `collect`
знає, як його зробити: якщо всі `Ok`, відповідає `Ok(список)`, а на першому `Err` зупиняється й повертає цю помилку.

Уміє він і складати `String` зі шматочків:

```rust
fn to_text(readings: &[Reading]) -> String {
    readings.iter().map(to_line).collect()
}
```

`to_line` приймає `&Reading`, а саме це й дає `iter()`, тож досить назви функції, замикання не потрібне.

### Крок 3: одиниці за місяцями

Для місяців потрібна таблиця: місяць — ключ, сума — значення. Це `BTreeMap`. Додайте вгорі:

```rust
use std::cmp::Reverse;
use std::collections::BTreeMap;
```

```rust
/// The units of each month, `2026-03`. A period counts for the month in which it ends.
fn by_month(readings: &[Reading]) -> BTreeMap<&str, u32> {
    let mut months = BTreeMap::new();
    for (day, units) in uses(readings) {
        let month = day.get(..7).unwrap_or(day);
        *months.entry(month).or_insert(0) += units;
    }
    months
}
```

- `day.get(..7)` — це перші сім байтів тексту, `2026-03`. Повертає `Option`, бо текст може бути коротшим; тоді беремо
  слово цілком.
- `entry(month)` знаходить місце для цього ключа, `or_insert(0)` кладе туди 0, якщо там ще порожньо, і дає `&mut` на
  значення. `*... += units` додає до нього. Один рядок замість «подивитися, якщо немає, то вставити, інакше змінити».

Звичайний `for` тут кращий за ланцюжок: цикл крок за кроком змінює одну таблицю, і це видно.

`BTreeMap` тримає ключі впорядкованими, тому місяці виходять по порядку. `HashMap` робить те саме трохи швидше, але
порядок у нього щоразу інший. Беріть його, коли порядок не важливий.

Тепер виведення:

```rust
/// A line for each month, then the two months with the most units, the highest first.
fn show_months(path: &str) -> Result<(), AppError> {
    let readings = load(path)?;
    let months = by_month(&readings);
    for (month, units) in &months {
        println!("{month}: {units}");
    }
    let mut order: Vec<(&str, u32)> = months.into_iter().collect();
    order.sort_by_key(|(_, units)| Reverse(*units));
    let names: Vec<&str> = order.iter().take(2).map(|(month, _)| *month).collect();
    println!("most in: {}", names.join(", "));
    Ok(())
}
```

- `into_iter()` видає самі значення і витрачає колекцію. Після цього рядка `months` уже немає, та він нам більше й не
  потрібен.
- `sort_by_key` питає в замикання, за яким значенням сортувати. `Reverse` перевертає порядок, тож найбільше йде першим.
- `take(2)` пропускає щонайбільше два значення.

У `run`, перед перевіркою usage:

```rust
    if args.len() == 2 && args[1] == "months" {
        return show_months(&args[0]);
    }
```

У тексті usage теж згадайте `months` і запустіть:

```bash
cargo run -- readings.txt months
```

> Уявіть лінію на кухні їдальні: одна людина бере овочі, друга відкидає зіпсовані, третя ріже, остання складає в казан.
> Наперед ніхто не ріже: кожен працює, коли попросить наступний. `filter` — друга людина, `map` — третя, `collect` —
> казан. Де порівняння не працює: люди працюють одночасно, а ітератор проводить через усю лінію **одне** значення і лише
> тоді береться за наступне.

## 4. Зламайте

У `show_months` приберіть `&` з `for (month, units) in &months` і зберіть:

```bash
cargo build
```

```text
error[E0382]: use of moved value: `months`
```

`for x in months` сам викликає `into_iter()`, тож цикл забирає всю таблицю, і рядку після нього нічого не лишається. З
`&` цикл лише позичає. Три способи поруч:

| Ви пишете | Цикл отримує | Після цього список |
| --- | --- | --- |
| `for x in &list` або `list.iter()` | `&T`, щоб читати | лишається |
| `for x in &mut list` або `list.iter_mut()` | `&mut T`, щоб змінювати на місці | лишається, зі змінами |
| `for x in list` або `list.into_iter()` | `T`, саме значення | витрачено |

Поверніть `&` на місце.

## Короткі правила

- **Ланцюжок** добрий для «з цього списку зробити той»: відібрати, змінити, додати. **`for`** добрий, коли змінюється
  кілька речей, коли ви друкуєте або виходите раніше. Помітної різниці у швидкості немає.
- `collect` має знати тип: напишіть його біля змінної (`let names: Vec<&str> = ...`) або в результаті функції. Інакше
  компілятор скаже «type annotations needed».
- `max_by_key` дає **останнє** з кількох рівних значень, а `min_by_key` — **перше**. Якщо важливо, хто переможе,
  напишіть на це тест. Саме тому `highest` лишився з циклом: він береже перше.
- Ланцюжок, довший за п'ять-шість кроків, вартий назви посередині.

> **За бажанням.** Усе це тримається на одному трейті. `Iterator` вимагає єдиного методу, `next`, який повертає
> `Some(value)`, а в кінці `None`; `map`, `filter`, `sum` і десятки інших — це його методи за замовчуванням. Напишіть
> `next` для свого типу, і він отримає їх усі. Саме це робить остання вправа.

## 5. Ваша черга

Ще два інструменти: `text.split(',')` — це ітератор по частинах між комами, а `part.trim()` прибирає пробіли довкола
тексту.

Сім задач про замовлення маленької крамниці, у [`code/src/lib.rs`](code/src/lib.rs). Перші три спробуйте написати
ланцюжками, без `for`:

```bash
cargo test -p iterators -- --ignored
```

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

Наступний блок стандартного курсу — «Володіння: глибше»: тексти, які структура лише позичає, і значення з кількома
власниками.
