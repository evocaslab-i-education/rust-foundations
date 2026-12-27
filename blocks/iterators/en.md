# Iterators and closures

> **You need first:** [Traits and types](../traits/en.md).

Three functions of the program walk over the periods, and each repeats the same loop. Now a fourth wish arrives: how
many units went into each month? This time you write the walk once, and the rest becomes short.

**In short:** an **iterator** gives out values one by one. You build a chain of small steps (keep these, change those,
add them up), and the last step pulls the values through.

**New here:** closures as arguments, `iter`, `filter_map`, `map`, `sum`, `collect`, maps with a key (`BTreeMap`),
sorting by a key.

## 1. Run it

In the course folder:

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

A period counts for the month in which it **ends**.

## 2. Predict

This program does not use the meter. What does it print, and in which order? Write down every line, then run it in a
new package or on [play.rust-lang.org](https://play.rust-lang.org).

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
<summary>What it prints, and why</summary>

```text
start
doubling 1
2
doubling 2
4
```

`map` alone does nothing: it only remembers what to do. Each turn of the `for` asks for **one** value, and only then the
closure runs. After `break` nobody asks any more, so 3 is never doubled. Iterators are **lazy**.

</details>

## 3. Build

Go on in your own `meterbook` package. The whole program of each step is in [`code/examples`](code/examples), and that
of the last one is in [`code/src`](code/src/main.rs). Copy the new, longer [`readings.txt`](code/data/readings.txt) over
the old one. `price.rs` does not change.

An item you already have is **replaced**, and a new one is added.

### Step 1: one walk for all

`total`, `print_cost` and `highest` all go through `readings.windows(2)`, ask `use_between` and skip whatever is not
`Units`. Write that part once:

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

Read the chain from top to bottom:

- `windows(2)` is already an iterator: it gives each pair of neighbours.
- `filter_map` calls the closure for every pair. `Some(value)` goes on, `None` is dropped.
- `collect()` pulls all values and puts them into a collection. Which one? The return type says it: a `Vec`.

A closure is the small function between the bars that you know from `map_err`: `|pair|` is its parameter, and the
expression after it is its result. Here the expression is a whole `match`.

Two functions become shorter:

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

- `iter()` gives a reference to each element, so `units` is a `&u32` and `*units` is the number.
- `map` turns each value into another one, here a pair into cents. `sum` adds them all up.
- The closure uses `price`, which is not its parameter. A closure may use the variables around it; an ordinary `fn`
  cannot.

The program must print what it printed before:

```bash
cargo run -- readings.txt cost 26
cargo test
```

The last line of the first command is `total: 90.74`.

### Step 2: collect with errors, collect into a text

`parse_text` grows a `Vec` with `push` and stops at the first bad line. `collect` can do that too:

```rust
/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| parse_line(line).map_err(|error| AppError::Line(index + 1, error)))
        .collect()
}
```

Each step gives a `Result<Reading, AppError>`, but the function returns **one** `Result` with a whole list inside.
`collect` knows how to make it: when all are `Ok`, it answers `Ok(list)`; at the first `Err` it stops and answers with
that error.

It can also build a `String` from pieces:

```rust
fn to_text(readings: &[Reading]) -> String {
    readings.iter().map(to_line).collect()
}
```

`to_line` takes a `&Reading`, which is exactly what `iter()` gives, so its name is enough and no closure is needed.

### Step 3: units by month

For the months we need a table: the month is the key, the sum is the value. That is a `BTreeMap`. Add at the top:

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

- `day.get(..7)` is the first seven bytes of the text, `2026-03`. It returns an `Option`, because the text may be
  shorter; then we take the whole word.
- `entry(month)` finds the place for this key, `or_insert(0)` puts 0 there if it is still empty, and gives a `&mut` to
  the value. `*... += units` adds to it. This one line replaces "look, and if it is not there, insert, else change".

A plain `for` is better here than a chain: the loop changes one table step by step, and you can see it.

`BTreeMap` keeps its keys sorted, so the months come out in order. `HashMap` does the same work a little faster, but its
order is different on every run. Take it when the order does not matter.

Now the output:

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

- `into_iter()` gives the values themselves and uses the collection up. `months` is gone after this line, and we do not
  need it any more.
- `sort_by_key` asks the closure by which value to sort. `Reverse` turns the order around, so the highest comes first.
- `take(2)` lets through at most two values.

In `run`, before the check of the usage:

```rust
    if args.len() == 2 && args[1] == "months" {
        return show_months(&args[0]);
    }
```

Mention `months` in your usage text too, and run:

```bash
cargo run -- readings.txt months
```

> Think of a line in a canteen kitchen: one person takes the vegetables, the next throws out the bad ones, the third
> cuts, the last fills the pot. Nobody cuts in advance; each works when the next one asks. `filter` is the second
> person, `map` the third, `collect` the pot. Where the picture breaks: people work at the same time, while an iterator
> takes **one** value through the whole line, and only then the next.

## 4. Break it

In `show_months`, delete the `&` in `for (month, units) in &months`, and build:

```bash
cargo build
```

```text
error[E0382]: use of moved value: `months`
```

`for x in months` calls `into_iter()` for you, so the loop takes the whole table, and nothing is left for the line after
it. With `&` the loop only borrows. The three ways side by side:

| You write | The loop gets | Afterwards the list is |
| --- | --- | --- |
| `for x in &list` or `list.iter()` | `&T`, to read | still there |
| `for x in &mut list` or `list.iter_mut()` | `&mut T`, to change in place | still there, changed |
| `for x in list` or `list.into_iter()` | `T`, the value itself | used up |

Put the `&` back.

## Short rules

- A **chain** is good for "from this list make that one": filter, change, add up. A **`for`** is good when several
  things change, when you print, or when you leave early. Neither is faster in a way you would notice.
- `collect` needs to know the type: write it at the variable (`let names: Vec<&str> = ...`) or in the function's result.
  Otherwise the compiler says "type annotations needed".
- `max_by_key` gives the **last** of several equal values, and `min_by_key` the **first**. If it matters which one wins,
  write a test for it. This is why `highest` still has its loop: it keeps the first.
- A chain longer than five or six steps deserves a name in the middle.

> **Optional.** All of this rests on one trait. `Iterator` asks for a single method, `next`, which returns `Some(value)`
> or, at the end, `None`; `map`, `filter`, `sum` and dozens of others are its default methods. Write `next` for your own
> type, and it gets all of them. The last exercise does that.

## 5. Your turn

Two more tools: `text.split(',')` is an iterator over the parts between commas, and `part.trim()` removes the spaces
around a text.

Seven tasks about the orders of a small shop, in [`code/src/lib.rs`](code/src/lib.rs). Try the first three as chains
without `for`:

```bash
cargo test -p iterators -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

The next block of the standard course is "Ownership, deeper": texts that a struct only borrows, and values with several
owners.
