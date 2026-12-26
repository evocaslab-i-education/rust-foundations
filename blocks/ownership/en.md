# Ownership and memory

> **You need first:** [Basics](../basics/en.md).

Last time the report came from a file. Now the program can write to that file: the command `add` adds a reading and
checks that it is not smaller than the one before. On the way you learn how Rust frees memory without a garbage
collector, and why the compiler refuses some programs that look right.

**In short:** every value has one owner; others may **borrow** it for a while, and while somebody borrows, the owner
cannot break the value or throw it away.

**New here:** moves, borrowing with `&` and `&mut`, slices, when you need `clone`.

> Picture a library book. It is written down to one person (the owner). It can be lent for reading, to several readers
> at once, but while it is being read nobody tears out or glues in pages. Whoever writes notes into it holds the book
> alone. Where the picture breaks: a book can get lost, while Rust checks everything before the program runs and does
> not let a program with a "lost book" compile. Also, a real book is not copied, while a value can be `clone`d.

## 1. Run it

In the course folder, make a copy of the file, so that the program does not change the original:

```bash
mkdir -p target
cp blocks/ownership/code/data/readings.txt target/book.txt
cargo run -p ownership -- target/book.txt add 2026-05-31 180
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
2026-04-30 .. 2026-05-31: used 115
highest: 150 units, up to 2026-03-31
```

Open `target/book.txt`: the line `2026-05-31 180` has appeared at the end.

## 2. Predict

What will each command print, and will the file change? Write it down, then run.

```bash
cargo run -p ownership -- target/book.txt add 2026-06-30 100
cargo run -p ownership -- target/book.txt add 2026-06-30 3 new
```

## 3. Build

Go on in your own `meterbook` package. The whole program of each step is in [`code/examples`](code/examples), and that
of the last one is [`code/src/main.rs`](code/src/main.rs). Copy [`code/data/readings.txt`](code/data/readings.txt) to
your folder.

### Step 1: `add` puts a reading into the list

```rust
fn add(readings: &mut Vec<Reading>, reading: Reading) {
    readings.push(reading);
}
```

`main` now takes the path of the file, and after it, optionally, `add day value`:

```rust
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let mut readings = match fs::read_to_string(&args[0]) {
        Ok(text) => parse_text(&text),
        Err(error) => {
            eprintln!("cannot read {}: {error}", args[0]);
            return;
        }
    };
    if args.len() > 1 {
        match parse_line(&args[2..].join(" ")) {
            Some(reading) => add(&mut readings, reading),
            None => eprintln!("give a day, a value and, after a replacement, the word new"),
        }
    }
    report(&readings);
}
```

```bash
cargo run -- readings.txt add 2026-05-31 180
```

The report has a new line, but the file does not change yet. `&args[2..]` is a slice: a view of the words from the
third one on. `join(" ")` glues them back into a line that `parse_line` already reads.

**Here are two different ways to hand over a value.** Look at the signature of `add`:

- `reading: Reading` means "give me the reading". It **moves** into the function, and `push` moves it on into the
  list. Now the list owns the reading, and the old name `reading` cannot be used.
- `readings: &mut Vec<Reading>` means "lend me the list so that I can change it". The list stays with `main`, so
  after the call we print the report without trouble.

Three rules, from which everything follows:

1. Every value has one owner: a variable, a field, an element of a collection.
2. When the owner goes out of scope, the value is dropped and its memory is freed.
3. Ownership can be passed to a new owner; the old name cannot be used after that.

Why? The text in `day` lives on the **heap**: next to the owner there is only a small header with a pointer, a length
and a capacity. Values of a fixed size, such as a `u32`, can live right on the stack. If two names both thought they
owned one text, it would be freed twice. A move copies the header and forbids the old name:

```rust
let a = String::from("hi");
let b = a;              // a move: only the header is copied, the text stays where it is
println!("{a}");        // error E0382: borrow of moved value: `a`
println!("{b}");
```

Types that own nothing on the heap (numbers, `bool`, `char`, `&T` references, tuples and arrays of these) are
`Copy`: in `let b = a` the bits are copied, and both names go on working. Your own type can have
`#[derive(Clone, Copy)]` if all its fields are `Copy`; a type with its own cleanup code (`Drop`) cannot. `clone()` is
an explicit and possibly expensive duplicate: a new buffer on the heap. Use it when you need two independent values,
not to silence the compiler. You can run these rules in miniature from the course folder (not from `meterbook`):

```bash
cargo run -p ownership --example rules
```

### Step 2: compare with the last one first

A reading cannot go down, except after a replaced meter. `add` now says whether it added:

```rust
#[derive(Debug, PartialEq)]
enum Added {
    Yes,
    WentDown,
}

/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Added {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => Added::WentDown,
        _ => {
            readings.push(reading);
            Added::Yes
        }
    }
}
```

`main` has to check the answer:

```rust
            Some(reading) => {
                if add(&mut readings, reading) == Added::WentDown {
                    eprintln!("not added: the value is smaller than the last one");
                }
            }
```

```bash
cargo run -- readings.txt add 2026-06-30 60
```

```text
not added: the value is smaller than the last one
```

- `readings.last()` gives an `Option<&Reading>`: a **borrowed** last reading, if the list is not empty. It is not a
  copy.
- `use_between(last, &reading)` only looks at both, so it takes `&Reading`.
- The `if` after a pattern in `match` is an extra condition of the arm (a guard).
- The borrow `last` ends where it is used for the last time. That is why `push` is allowed in the second arm.

### Step 3: save the file

If a line could not be read, the file must not be written: the skipped line would be gone for good. So `parse_text`
now returns an `Option` instead of skipping bad lines:

```rust
/// All readings, or `None` when some line is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Option<Vec<Reading>> {
    let mut readings = Vec::new();
    for line in text.lines() {
        let Some(reading) = parse_line(line) else {
            eprintln!("not a reading: {line}");
            return None;
        };
        readings.push(reading);
    }
    Some(readings)
}

fn to_line(reading: &Reading) -> String {
    match reading.kind {
        Kind::Ordinary => format!("{} {}\n", reading.day, reading.value),
        Kind::NewMeter => format!("{} {} new\n", reading.day, reading.value),
    }
}

fn to_text(readings: &[Reading]) -> String {
    let mut text = String::new();
    for reading in readings {
        text.push_str(&to_line(reading));
    }
    text
}

fn load(path: &str) -> Option<Vec<Reading>> {
    match fs::read_to_string(path) {
        Ok(text) => parse_text(&text),
        Err(error) => {
            eprintln!("cannot read {path}: {error}");
            None
        }
    }
}

/// Add the reading that `words` describe and save the file. `false` when nothing was saved.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> bool {
    let Some(reading) = parse_line(&words.join(" ")) else {
        eprintln!("give a day, a value and, after a replacement, the word new");
        return false;
    };
    if add(readings, reading) == Added::WentDown {
        eprintln!("not added: the value is smaller than the last one");
        return false;
    }
    if let Err(error) = fs::write(path, to_text(readings)) {
        eprintln!("cannot write {path}: {error}");
        return false;
    }
    true
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let path = &args[0];
    let Some(mut readings) = load(path) else {
        return;
    };
    if args.len() > 1 && !add_and_save(path, &mut readings, &args[2..]) {
        return;
    }
    report(&readings);
}
```

Now the reading stays in the file:

```bash
cargo run -- readings.txt add 2026-06-30 70
```

```text
2026-01-31 .. 2026-02-28: used 140
2026-02-28 .. 2026-03-31: used 150
2026-03-31 .. 2026-04-15: new meter
2026-04-15 .. 2026-04-30: used 60
2026-04-30 .. 2026-06-30: used 5
highest: 150 units, up to 2026-03-31
```

Open `readings.txt`: the line `2026-06-30 70` is at its end.

- `!` before a condition means "not".
- `let Some(reading) = ... else { ... }` names the value, and when there is none, runs the block, which must leave.
- `add_and_save` gets `&mut Vec<Reading>` and passes it on to `add`: something borrowed can be borrowed again.
- `fs::write` replaces the whole file. If power fails in the middle of writing, the file can be damaged; later in the
  course the data lives in a database.

### Step 4: remove one `clone`

`highest` has `pair[1].day.clone()`: each time a higher period is found, a new `String` is made. The clone is not
needed, because the day is already in `readings`. Return a reference to it:

```rust
/// The day that ends the period with the most units, borrowed from `readings`.
fn highest(readings: &[Reading]) -> Option<(&str, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.as_str(), units));
            }
        }
    }
    best
}
```

`as_str()` gives a `&str` view of a `String`, without a copy. The report prints the same.

**What it cost.** The result is now borrowed from `readings`, so while you hold it, the list cannot be changed. Try
replacing `report(&readings);` in `main` for a moment with:

```rust
    let best = highest(&readings);
    if let Some(extra) = parse_line("2026-12-31 999") {
        add(&mut readings, extra);
    }
    println!("{best:?}");
    report(&readings);
```

```text
error[E0502]: cannot borrow `readings` as mutable because it is also borrowed as immutable
```

`{:?}` prints a value in its debugging form, so you see the `Some(...)` too.

With the `clone` the same program would compile: the copy would be its own. This is the usual trade: a copy gives
freedom and costs memory, a borrow is cheap but holds the owner. Put `report(&readings);` back.

[What happens to a value when you pass or borrow it](pictures.yaml#borrow-rules)

> If you hand a friend your only paper notebook, they have it now and you can no longer read it — that is a move. If
> you read out a phone number, both of you have it — that is Copy. If you photocopy the whole notebook, each of you
> has a separate copy to mark up independently, though it costs time and paper — that is clone. Where the picture
> breaks: in life you can forget you gave the notebook away and reach for it anyway, while Rust stops you before the
> program even runs.

## 4. Break it

For a moment rewrite `add` so that it remembers a reference to the last reading, adds the new one and prints the old:

```rust
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Added {
    let last = &readings[readings.len() - 1];
    readings.push(reading);
    println!("the value before was {}", last.value);
    Added::Yes
}
```

```text
error[E0502]: cannot borrow `*readings` as mutable because it is also borrowed as immutable
  --> src/main.rs:41:5
   |
40 |     let last = &readings[readings.len() - 1];
   |                 -------- immutable borrow occurs here
41 |     readings.push(reading);
   |     ^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
42 |     println!("the value before was {}", last.value);
   |                                         ---------- immutable borrow later used here
```

(Your line numbers may differ.) Why does the compiler object? `push` may have no room in the old buffer. Then it
copies all the elements into a bigger one and frees the old one, and `last` is left pointing into nothing:

```text
Before the push: room for 3 readings, and all 3 are taken.

  readings ──> [ pointer | length 3 | capacity 3 ]
                    │
                    ▼
                 [ r1 ][ r2 ][ r3 ]
                               ▲
  last ────────────────────────┘

After the push: there was no room, so the elements moved and the old buffer was freed.

  readings ──> [ pointer | length 4 | capacity 6 ]
                    │
                    ▼
                 [ r1 ][ r2 ][ r3 ][ r4 ][    ][    ]

                 [ freed memory ]
                               ▲
  last ────────────────────────┘   points into nothing
```

Not every `push` grows the buffer: while there is room, it stays where it is. But the compiler must be right
**always**, so it forbids this every time. Run the `rules` example and watch the capacity jump from 3 to 6.

**To repair** it without holding a reference, copy what you need first (`let before = last.value;`, as a `u32` is
`Copy`), then `push` and print `before`. Or print before the `push`. Before you go on, put
the `add` function of step 2 back.

### All about borrowing in one place

- `&T` is a shared reference: you can read, and there may be many of them at once.
- `&mut T` is an exclusive reference: read and write, and no other reference to the same data is in use then.
- A borrow ends at its **last use**, not at the end of the block.

| Code | When it happens | First line of the message |
| --- | --- | --- |
| E0382 | you use something that was already moved | borrow of moved value: `a` |
| E0499 | two `&mut` to the same thing at once | cannot borrow `list` as mutable more than once at a time |
| E0502 | `&mut` while a `&` lives (or the other way) | cannot borrow `readings` as mutable because it is also borrowed as immutable |
| E0505 | you move what is borrowed | cannot move out of `name` because it is borrowed |
| E0507 | you take a value from behind a reference, like `names[0]` | cannot move out of index of `Vec<String>` |
| E0596 | you change a variable without `mut` | cannot borrow `list` as mutable, as it is not declared as mutable |

`rustc --explain E0502` shows an explanation with an example. Read the whole message: the compiler draws where the
borrow started, where you got in the way and where the borrow is still used.

**Slices.** `&[T]` is a pointer and a length: a view of a part of an array or a `Vec`. `&str` is the same for UTF-8
text. Take slices as parameters (`&str` rather than `&String`, `&[T]` rather than `&Vec<T>`): the function then suits
more callers. Text is sliced at **byte** positions, and `&"Привіт"[0..1]` panics
(`end byte index 1 is not a char boundary`), because position 1 is inside a letter.

## 5. Your turn

Five tasks on other subjects, a playlist among them, in [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p ownership -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

The next block of the course is "Error handling". "Ownership, deeper" covers lifetimes, `Box`, `Rc`, `Arc`, cells,
`Cow`, conversions and `Pin`: take it before "Traits and types", which builds on it.
