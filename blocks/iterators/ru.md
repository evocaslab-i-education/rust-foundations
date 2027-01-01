# Итераторы и замыкания

> **Сначала нужно:** Трейты и типы.

Три функции программы проходят по периодам, и каждая повторяет один и тот же цикл. А тут появляется четвёртое желание:
сколько единиц ушло за каждый месяц? На этот раз вы напишете этот проход один раз, а остальное станет коротким.

**Коротко:** **итератор** выдаёт значения по одному. Вы составляете цепочку из маленьких шагов (эти оставить, те
изменить, всё сложить), а последний шаг протягивает через неё значения.

**Новое здесь:** замыкания как аргументы, `iter`, `filter_map`, `map`, `sum`, `collect`, таблицы с ключом (`BTreeMap`),
сортировка по ключу.

## 1. Запустите

В папке курса:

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

Период засчитан тому месяцу, в котором он **закончился**.

## 2. Предскажите

Эта программа обходится без счётчика. Что она напечатает и в каком порядке? Запишите каждую строку, а потом запустите её
в новом пакете или на [play.rust-lang.org](https://play.rust-lang.org).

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
<summary>Что она печатает и почему</summary>

```text
start
doubling 1
2
doubling 2
4
```

Сам по себе `map` ничего не делает: он только запоминает, что нужно сделать. Каждый оборот `for` просит **одно**
значение, и лишь тогда срабатывает замыкание. После `break` никто уже не просит, поэтому 3 так и не удвоилось. Итераторы
**ленивы** (lazy).

</details>

## 3. Соберите

Продолжайте в своём пакете `meterbook`. Полная программа каждого шага лежит в [`code/examples`](code/examples), а
последнего — в [`code/src`](code/src/main.rs). Скопируйте новый, более длинный
[`readings.txt`](code/data/readings.txt) поверх старого. `price.rs` не меняется.

То, что у вас уже есть, нужно **заменить**, а новое — добавить.

### Шаг 1: один проход для всех

`total`, `print_cost` и `highest` проходят по `readings.windows(2)`, спрашивают `use_between` и пропускают всё, что не
`Units`. Напишите эту часть один раз:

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

Читайте цепочку сверху вниз:

- `windows(2)` — это уже итератор: он выдаёт каждую пару соседей.
- `filter_map` вызывает замыкание для каждой пары. `Some(value)` идёт дальше, `None` отбрасывается.
- `collect()` вытягивает все значения и складывает их в коллекцию. В какую именно? Это говорит тип результата: в `Vec`.

Замыкание (closure) — это маленькая функция между чертами, знакомая вам по `map_err`: `|pair|` — её параметр, а
выражение дальше — её результат. Здесь это выражение — целый `match`.

Две функции становятся короче:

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

- `iter()` даёт ссылку на каждый элемент, поэтому `units` имеет тип `&u32`, а `*units` — это само число.
- `map` превращает каждое значение в другое, здесь пару в копейки. `sum` всё складывает.
- Замыкание пользуется `price`, хотя это не его параметр. Замыканию доступны переменные вокруг него, а обычной `fn` —
  нет.

Программа должна печатать то же, что и раньше:

```bash
cargo run -- readings.txt cost 26
cargo test
```

Последняя строка первой команды: `total: 90.74`.

### Шаг 2: собрать с ошибками, собрать в текст

`parse_text` наращивает `Vec` через `push` и останавливается на первой плохой строке. `collect` тоже так умеет:

```rust
/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| parse_line(line).map_err(|error| AppError::Line(index + 1, error)))
        .collect()
}
```

Каждый шаг даёт `Result<Reading, AppError>`, а функция возвращает **один** `Result` с целым списком внутри. `collect`
знает, как его сделать: если все `Ok`, отвечает `Ok(список)`, а на первом `Err` останавливается и возвращает эту ошибку.

Умеет он и складывать `String` из кусочков:

```rust
fn to_text(readings: &[Reading]) -> String {
    readings.iter().map(to_line).collect()
}
```

`to_line` принимает `&Reading`, а именно это и даёт `iter()`, поэтому достаточно имени функции, замыкание не нужно.

### Шаг 3: единицы по месяцам

Для месяцев нужна таблица: месяц — ключ, сумма — значение. Это `BTreeMap`. Добавьте в начало:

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

- `day.get(..7)` — это первые семь байтов текста, `2026-03`. Возвращает `Option`, потому что текст может быть короче;
  тогда берём слово целиком.
- `entry(month)` находит место для этого ключа, `or_insert(0)` кладёт туда 0, если там ещё пусто, и даёт `&mut` на
  значение. `*... += units` прибавляет к нему. Одна строка вместо «посмотреть, если нет — вставить, иначе изменить».

Обычный `for` здесь лучше цепочки: цикл шаг за шагом меняет одну таблицу, и это видно.

`BTreeMap` хранит ключи упорядоченными, поэтому месяцы выходят по порядку. `HashMap` делает то же самое чуть быстрее, но
порядок у него каждый раз другой. Берите его, когда порядок не важен.

Теперь вывод:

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

- `into_iter()` выдаёт сами значения и расходует коллекцию. После этой строки `months` уже нет, да она нам больше и не
  нужна.
- `sort_by_key` спрашивает у замыкания, по какому значению сортировать. `Reverse` переворачивает порядок, поэтому
  наибольшее идёт первым.
- `take(2)` пропускает не больше двух значений.

В `run`, перед проверкой usage:

```rust
    if args.len() == 2 && args[1] == "months" {
        return show_months(&args[0]);
    }
```

В тексте usage тоже упомяните `months` и запустите:

```bash
cargo run -- readings.txt months
```

> Представьте линию на кухне столовой: один человек берёт овощи, второй выбрасывает испорченные, третий режет, последний
> складывает в котёл. Заранее никто не режет: каждый работает, когда попросит следующий. `filter` — второй человек,
> `map` — третий, `collect` — котёл. Где сравнение не работает: люди работают одновременно, а итератор проводит через
> всю линию **одно** значение и только потом берётся за следующее.

## 4. Сломайте

В `show_months` уберите `&` из `for (month, units) in &months` и соберите:

```bash
cargo build
```

```text
error[E0382]: use of moved value: `months`
```

`for x in months` сам вызывает `into_iter()`, поэтому цикл забирает всю таблицу, и строке после него ничего не остаётся.
С `&` цикл только заимствует. Три способа рядом:

| Вы пишете | Цикл получает | После этого список |
| --- | --- | --- |
| `for x in &list` или `list.iter()` | `&T`, чтобы читать | остаётся |
| `for x in &mut list` или `list.iter_mut()` | `&mut T`, чтобы менять на месте | остаётся, с изменениями |
| `for x in list` или `list.into_iter()` | `T`, само значение | израсходован |

Верните `&` на место.

## Короткие правила

- **Цепочка** хороша для «из этого списка сделать тот»: отобрать, изменить, сложить. **`for`** хорош, когда меняется
  несколько вещей, когда вы печатаете или выходите раньше. Заметной разницы в скорости нет.
- `collect` должен знать тип: напишите его у переменной (`let names: Vec<&str> = ...`) или в результате функции. Иначе
  компилятор скажет «type annotations needed».
- `max_by_key` даёт **последнее** из нескольких равных значений, а `min_by_key` — **первое**. Если важно, кто победит,
  напишите на это тест. Именно поэтому `highest` остался с циклом: он бережёт первое.
- Цепочка длиннее пяти-шести шагов заслуживает имени посередине.

> **По желанию.** Всё это держится на одном трейте. `Iterator` требует единственного метода, `next`, который возвращает
> `Some(value)`, а в конце `None`; `map`, `filter`, `sum` и десятки других — его методы по умолчанию. Напишите `next`
> для своего типа, и он получит их все. Именно это делает последнее упражнение.

## 5. Ваша очередь

Ещё два инструмента: `text.split(',')` — это итератор по частям между запятыми, а `part.trim()` убирает пробелы вокруг
текста.

Семь задач о заказах маленького магазина, в [`code/src/lib.rs`](code/src/lib.rs). Первые три попробуйте написать
цепочками, без `for`:

```bash
cargo test -p iterators -- --ignored
```

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

Следующий блок стандартного курса — «Владение: глубже»: тексты, которые структура только заимствует, и значения с
несколькими владельцами.
