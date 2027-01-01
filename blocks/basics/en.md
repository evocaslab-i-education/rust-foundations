# Basics

> **You need first:** [Intro](../intro/en.md).

Last time the program took two readings from the command line. Now there are many readings, they are in a file, and
the program makes a report of them: how much was used in each period and when the most was used.

**New here:** `struct`, `enum`, `Vec`, a loop, `Option` in your own function, and text.

## 1. Run it

In the course folder:

```bash
cargo run -p basics -- blocks/basics/code/data/readings.txt
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
highest: 150 units, up to 2026-03-31
```

Open [`code/data/readings.txt`](code/data/readings.txt): each line has a day and a reading, and the word `new`
means that the meter was replaced and the new one started at this number.

## 2. Predict

Open the two other files, write down what the program will print, and only then run it.

```bash
cargo run -p basics -- blocks/basics/code/data/went-down.txt
cargo run -p basics -- blocks/basics/code/data/one-reading.txt
```

## 3. Build

Go on in your own `meterbook` package. The whole program of each step is in [`code/examples`](code/examples)
(that of the last step is [`code/src/main.rs`](code/src/main.rs)).

### Step 1: a reading has a day and a value

Replace the whole of `src/main.rs`:

```rust
struct Reading {
    day: String,
    value: u32,
}

fn main() {
    let first = Reading {
        day: String::from("2026-01-31"),
        value: 1200,
    };
    println!("{}: {}", first.day, first.value);
}
```

```text
2026-01-31: 1200
```

- A `struct` puts several values under one name and gives each its own name, a **field**. You reach a field with a
  dot: `first.day`.
- A `String` is text that the program owns. `"2026-01-31"` in quotes is a fixed piece of text built into the program;
  `String::from` makes an own copy of it.
- Variables do not change unless you write `let mut`. A second `let` with the same name makes a new variable, even of
  another type (this is called shadowing).
- There are several number types: `u32` without a sign, `i32` and `i64` with one (they can be negative), `f64` for
  fractions.
- Rust has no `null`. When a value may be missing, the type says so: `Option`, as in the block before.

### Step 2: a list, and comparing neighbours

Add the functions and replace `main`:

```rust
fn report(readings: &[Reading]) {
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        match next.value.checked_sub(previous.value) {
            Some(units) => println!("{} .. {}: used {units}", previous.day, next.day),
            None => println!("{} .. {}: the reading went down", previous.day, next.day),
        }
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Some(units) = pair[1].value.checked_sub(pair[0].value) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.clone(), units));
            }
        }
    }
    best
}

fn reading(day: &str, value: u32) -> Reading {
    Reading {
        day: day.to_string(),
        value,
    }
}

fn main() {
    let readings = vec![
        reading("2026-01-31", 1200),
        reading("2026-02-28", 1340),
        reading("2026-03-31", 1490),
    ];
    report(&readings);
}
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
highest: 150 units, up to 2026-03-31
```

- `vec![...]` makes a `Vec`, a list that can grow. All its elements have one type. An array `[u32; 3]`, unlike it, has
  a fixed length.
- Read `&[Reading]` as "look at a list of readings without taking it". That is why `main` says `report(&readings)`.
  Such a view of a list, or of a part of it, is called a **slice**. The next block shows why this matters.
- `windows(2)` gives each pair of neighbours in turn: (0, 1), then (1, 2). `for` walks over them. `pair[0]` is the
  first of the pair: counting starts at zero.
- `if let Some(units) = ...` runs its block only when there is a value. It is a shorter `match` with one arm that
  matters.
- `(String, u32)` is a **tuple**: two values of different types together. `Option<(String, u32)>` means "maybe there
  is a highest period, maybe there is nothing to compare yet". `match best` with `(_, most)` takes the second value of
  the tuple.
- `best` is empty at first and then remembers the highest period seen so far. That is why it needs `let mut`.
- `.clone()` makes a copy of the text, so that `best` has its own. It costs memory and time; you remove this copy in
  the next block. For now, **clone without worry**.
- The last expression of a function without `;` is its result: `best` in `highest`. `if` and `match` are expressions
  too, so their value can go into a variable, as with `is_higher`.

> **The error E0382 that you may meet.** If you hand a function the list itself instead of `&list`, the list **moves**
> into the function, and the old name cannot be used any more:
>
> ```rust
> fn count(readings: Vec<Reading>) -> usize {
>     readings.len()
> }
> ```
>
> ```text
> error[E0382]: borrow of moved value: `readings`
> ```
>
> (`usize` is the type of lengths and positions in a list: a whole number without a sign.)
>
> To repair it, take `&[Reading]` and pass `&readings`. Why Rust does this is taught in the "Ownership and memory"
> block, right after this one.

### Step 3: read the file

Instead of three readings written into the code, read a file. Remove the function `reading`.

```rust
use std::env;
use std::fs;
```

```rust
fn parse_line(line: &str) -> Option<Reading> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }
    match parts[1].parse::<u32>() {
        Ok(value) => Some(Reading {
            day: parts[0].to_string(),
            value,
        }),
        Err(_) => None,
    }
}

fn parse_text(text: &str) -> Vec<Reading> {
    let mut readings = Vec::new();
    for line in text.lines() {
        match parse_line(line) {
            Some(reading) => readings.push(reading),
            None => eprintln!("skipped: {line}"),
        }
    }
    readings
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("give the file with the readings");
        return;
    }
    match fs::read_to_string(&args[0]) {
        Ok(text) => report(&parse_text(&text)),
        Err(error) => eprintln!("cannot read {}: {error}", args[0]),
    }
}
```

Copy [`code/data/readings.txt`](code/data/readings.txt) into your `meterbook` folder and run:

```bash
cargo run -- readings.txt
```

```text
skipped: 2026-04-15 5 new
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-30: the reading went down
highest: 150 units, up to 2026-03-31
```

Two odd things: the line with `new` was skipped, and then the report wrongly says that the reading went down. Step 4
repairs this.

- `&str` is borrowed text: a view of somebody's string. A `String` owns its text and can grow. Both hold UTF-8, so
  `len()` counts **bytes**, not letters: `"Привіт".len()` is 12 and `"Привіт".chars().count()` is 6.
- `split_whitespace()` cuts a line at spaces, `lines()` cuts a text into lines.
- `Vec::new()` and `push` build a list one element at a time.
- `fs::read_to_string` reads the whole file. Like `parse`, it can fail, so it returns a `Result`.
- `collect()` and `to_string()` are still **a recipe** here: the first gathers the parts into a list, the second makes a
  `String` from a `&str`.

### Step 4: a replaced meter

A reading after a replacement cannot be compared with the one before. There are two kinds of reading and three results
of a comparison. For "one of several" there is `enum`:

```rust
enum Kind {
    Ordinary,
    NewMeter,
}

struct Reading {
    day: String,
    value: u32,
    kind: Kind,
}

/// What the difference between two neighbouring readings means.
#[derive(Debug, PartialEq)]
enum Use {
    Units(u32),
    NewMeter,
    WentDown,
}

fn use_between(previous: &Reading, next: &Reading) -> Use {
    match next.kind {
        Kind::NewMeter => Use::NewMeter,
        Kind::Ordinary => match next.value.checked_sub(previous.value) {
            Some(units) => Use::Units(units),
            None => Use::WentDown,
        },
    }
}
```

`parse_line` now accepts a third word. In a condition `&&` means "and", and `||` means "or":

```rust
fn parse_line(line: &str) -> Option<Reading> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 && parts[2] == "new" {
        Kind::NewMeter
    } else {
        return None;
    };
    match parts[1].parse::<u32>() {
        Ok(value) => Some(Reading {
            day: parts[0].to_string(),
            value,
            kind,
        }),
        Err(_) => None,
    }
}
```

And `report` and `highest` ask `use_between`:

```rust
fn report(readings: &[Reading]) {
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        let text = match use_between(previous, next) {
            Use::Units(units) => format!("used {units}"),
            Use::NewMeter => "new meter".to_string(),
            Use::WentDown => "the reading went down".to_string(),
        };
        println!("{} .. {}: {text}", previous.day, next.day);
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.clone(), units));
            }
        }
    }
    best
}
```

```bash
cargo run -- readings.txt
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
highest: 150 units, up to 2026-03-31
```

- A variant of an `enum` can carry data: `Use::Units(u32)` carries the number, `Use::WentDown` carries nothing.
- `#[derive(Debug, PartialEq)]` asks the compiler to write printing for debugging and comparison for equality: the
  tests need both.
- `format!` does what `println!` does, but returns a `String`.

> An `enum` is like a menu with several dishes: you pick exactly one. Where the picture breaks: from a menu you can
> order nothing, or ask for "something else", while a value of an `enum` is always one of the named variants, and the
> compiler knows all of them.

## 4. Break it

In `report`, delete the arm `Use::WentDown => ...` and build:

```bash
cargo build
```

```text
error[E0004]: non-exhaustive patterns: `Use::WentDown` not covered
  --> src/main.rs:67:26
   |
67 |         let text = match use_between(previous, next) {
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ pattern `Use::WentDown` not covered
   |
note: `Use` defined here
```

(Your line numbers may differ.) A `match` must have an arm for every variant. This is how an `enum` protects the
future: when somebody adds a fourth variant, the compiler shows every place that forgot it. Put the arm back.

> A train ticket always holds several named pieces of data together — date, car, seat: that is a `struct`. A folder of
> tickets from the whole year that grows each month is a `Vec`. And a ticket's status is exactly one of a few choices
> — valid, used, or refunded: that is an `enum`. Where the picture breaks: on paper someone can leave a blank line or
> scribble in the margin, while in Rust every field of a `struct` has a fixed type and must be filled in.

## 5. Your turn

Another subject: the table of results of a race. Five functions in [`code/src/lib.rs`](code/src/lib.rs); the types
`Outcome` and `Finish` are already there. Back in the course folder:

```bash
cargo test -p basics -- --ignored
```

Stuck? There are [hints](hints.en.md).

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

Nothing extra here yet. The next block, "Ownership and memory", explains `&`, moves and `clone`.
