# Ownership, deeper

> **You need first:** [Traits and types](../traits/en.md).

One owner, and others may borrow: that covers most programs. But sometimes a struct should keep a borrowed text. Sometimes a value really
has two owners, such as the price that is the same for all flats of a house. This block is for such cases.

**In short:** a lifetime such as `'t` says *from where* something is borrowed. `Cow` borrows as long as it can. `Rc` gives a value
several owners, and a cell lets them change it.

**New here:** lifetimes in structs and functions, `Cow`, `Rc`, `Cell`, `RefCell`.

## 1. Run it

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

Look into the file `used.txt` as well. Two of the four days are written with dots.

## 2. Predict

1. Four days are read from the file. How many new texts does the program make for them?
2. After the first two costs the price changes, once, from 26 to 30. Neither flat is touched. Why do both pay more?
3. There are two flats. Why does the price have three owners?

<details>
<summary>The answers</summary>

1. Two. The days that are right already are not copied: the program points to the place in the text where they stand.
2. Both flats hold the *same* price, not a copy each.
3. The function that made the price holds it too.

</details>

## 3. Build

Make a small package: `cargo new house`.

### Step 1: a struct that borrows

```rust
/// One line of the file. The day is not copied: it is a piece of the text of the file.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry<'t> {
    day: &'t str,
    units: u32,
}
```

`day` is not a `String` but a piece of the text of the file. That is cheap, but there is a condition: the text has to live at least as
long as the entry. This is what `'t` says. Read `Entry<'t>` as "an entry that borrows from a text, and we call the time for which that
text is there `'t`".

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

`Entry<'_>` means: there is a borrow in here, and the compiler sees by itself from where. It can only be from `text`, as there is no
other reference.

**A lifetime does not make anything live longer.** It only describes what is so, and the compiler checks whether it is true.

### Step 2: a function with two borrows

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

Now the compiler cannot guess: does the result borrow from `left` or from `right`? With `'t` in all three places you say: "from one of the
two, so both texts have to be there as long as the result is used."

When may you leave lifetimes out? If there is one reference among the arguments, the result borrows from it. In a method with `&self` it
borrows from `self`. In all other cases the compiler asks.

### Step 3: copy only if you must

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

`Cow` stands for *clone on write*. It is an enum with two cases: `Borrowed` points to the old text, `Owned` holds a new one. You can use
both like a `&str`. A function with the result `String` would have to copy every day, even the right ones.

### Step 4: one price, several owners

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

- **`Rc`** (*reference counted*) counts owners. `Rc::clone(&cents)` does not copy the price, it only adds one to the counter. When the last
  owner goes, the value goes.
- With several owners nobody may change the value just like that: the others could be reading it at this moment. A **cell** makes it possible
  all the same.
- **`Cell`** is for small `Copy` values: `get` takes a copy out, `set` puts a new one in. It never hands out a reference to what is
  inside, so nothing can go wrong.
- **`RefCell`** is for everything else, here a `Vec`. It hands out references with `borrow()` and `borrow_mut()`, and it checks the rule you know,
  many readers *or* one writer. But it does so while the program runs.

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

`write_on_board` takes only `&self`. That is what cells are for.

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

[Which wrapper for which case](pictures.yaml#smart-pointers)

> The flats of a house share a laundry room. Everybody has a key, and the room is given up only when the last tenant moves out: `Rc`. A
> list hangs on the door: whoever washes writes their name on it, and the others wait: `RefCell`. A guest's key card works only as
> long as the host lives there: a lifetime. Where the picture breaks: nobody waits at a `RefCell`. Whoever comes at the wrong moment
> makes the program panic.

## 4. Break it

**Forget where it comes from.** Write `fn higher(left: Entry<'_>, right: Entry<'_>) -> Entry<'_>`:

```text
error[E0106]: missing lifetime specifier
   = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `left` or `right`
```

**Let the text go too early.** You want a function that reads the file and gives back the entries:

```rust
fn load(path: &str) -> Vec<Entry<'_>> {
    let text = fs::read_to_string(path).unwrap_or_default();
    entries(&text)
}
```

```text
error[E0515]: cannot return value referencing local variable `text`
```

`text` belongs to `load` and ends with it. No lifetime helps here. Either the caller keeps the text, as `main` does in this program, or the
entries own their days: `day: String`. The second is no defeat. It is often the simpler way.

**Write twice at the same time.** In `write_on_board`, hold on to the board and ask it something:

```rust
let mut board = self.board.borrow_mut();
let lines = self.board.borrow().len();
```

It compiles. And then:

```text
RefCell already mutably borrowed
```

You have moved the check from the compiler to the running program. So keep a `borrow_mut()` as short as possible, best in one single line.

## Short rules

- First try without: one owner, short borrows, and a `clone` where it does not hurt.
- A struct with a lifetime is good for something short-lived, such as the lines of a text that you are reading. For things that stay, own the
  data.
- `Cow` where most values stay as they are.
- `Rc` for several owners in one thread, `Arc` for several threads.
- `Cell` for small values, `RefCell` for the rest, and a borrow of it only for a moment.
- `RefCell` does not cross to other threads. There you take a lock such as `Mutex`.

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): the longer of two texts, a `Cow`, a number that has to fit, a log behind a
`&self`, a chain of boxes, words that outlive their reader, and a house with one price.

```bash
cargo test -p ownership-deep -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- **`Box<T>`** is one owner of a value on the heap. You need it when a type contains itself, as in task 5: without the box the compiler could
  not tell how big it is (E0072).
- **`as` cuts silently.** `256_i64 as u8` is 0. `u8::try_from(256_i64)` gives an error instead. For your own types you implement `TryFrom`, or
  `From` if it always works.
- **`'static`** means "there until the program ends", like a text that stands in quotation marks in the code.
- **Rings.** Two values that hold each other through `Rc` are never freed. `Weak` is an `Rc` that does not count as an owner.
- **`Pin`** promises that a value is not moved in memory any more. You need it when you write futures by hand, and otherwise hardly ever.
