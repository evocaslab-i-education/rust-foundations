# Traits and types

> **You need first:** [Error handling](../errors/en.md).

So far the program counts units. The bill, though, comes in money, and the supplier offers two prices: one is the same
for every unit, the other is low at first and rises after a limit. Which is cheaper for you?

**In short:** a **trait** is a list of what a type can do. Code that asks only for the trait works with every type that
has it, also with one you write next year.

**New here:** methods and `impl`, modules (`mod`, `pub`), `trait`, generic functions, `Box<dyn Trait>`, your own
`Display`.

## 1. Run it

In the course folder:

```bash
cargo run -p traits -- blocks/traits/code/data/readings.txt cost 26 20/100/35
```

```text
26 for each unit: 91.00
20 up to 100 units, then 35: 83.50
cheapest: 20 up to 100 units, then 35
```

A price is one word. `26` means 26 cents for each unit. `20/100/35` means 20 cents for each of the first 100 units of a
period, and 35 cents for each unit after them.

## 2. Predict

The three periods of the file used 140, 150 and 60 units. The high part of the second price now becomes 60 cents.
Which price wins, and what does the second one cost? Work it out on paper, then run.

```bash
cargo run -p traits -- blocks/traits/code/data/readings.txt cost 26 20/100/60
```

## 3. Build

Go on in your own `meterbook` package. The whole program of each step is in [`code/examples`](code/examples), and that
of the last one is in [`code/src`](code/src/main.rs). They grow from the program of "Error handling". If yours has a
web server since then, keep it: the changes fit there too. Copy [`readings.txt`](code/data/readings.txt) over the old
one.

As before, an item you already have is **replaced**, and a new one is added.

### Step 1: a struct that can do something

`main.rs` is getting long, so prices move into a file of their own. Create `src/price.rs`:

```rust
//! What the used units cost.

/// The same price for every unit, in cents.
pub struct Flat {
    pub cents: u32,
}

impl Flat {
    pub fn cost(&self, units: u32) -> u64 {
        u64::from(self.cents) * u64::from(units)
    }
}
```

- `impl Flat { ... }` holds the functions that belong to `Flat`. One whose first parameter is `self` is a **method**:
  you call it with a dot, `price.cost(140)`, and `self` is the value before the dot.
- `&self` borrows that value, exactly like `&` in any other parameter. `&mut self` would let the method change it, and
  plain `self` would take it away from the caller.
- `u64::from` turns a `u32` into a `u64`. A large price times many units may not fit in a `u32`.

A file is a **module**. At the top of `main.rs`, tell the program that it exists, and take a name out of it:

```rust
mod price;

use price::Flat;
```

What a module holds is private: `main.rs` sees only what is marked `pub`, and that goes for the struct, for each field
and for each method on its own.

A price that cannot be read is one more failure. Give `AppError` the variant `Price(String)`, and add a line to the
`match` of `describe` and a pattern to the one of `exit_code`:

```rust
        AppError::Price(word) => format!("`{word}` is not a price"),
```

```rust
        | AppError::Price(_) => 2,
```

Now the command. Add this function:

```rust
fn show_cost(path: &str, words: &[String]) -> Result<(), AppError> {
    let readings = load(path)?;
    let Ok(cents) = words[0].parse::<u32>() else {
        return Err(AppError::Price(words[0].clone()));
    };
    let price = Flat { cents };
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            println!("{}: {units} units cost {}", pair[1].day, price.cost(units));
        }
    }
    Ok(())
}
```

and make these the first lines of `run`:

```rust
    if args.len() > 2 && args[1] == "cost" {
        return show_cost(&args[0], &args[2..]);
    }
```

Mention `cost <price>...` in your usage text too.

```bash
cargo run -- readings.txt cost 26
```

```text
2026-02-28: 140 units cost 3640
2026-03-31: 150 units cost 3900
2026-04-30: 60 units cost 1560
```

The amounts are in cents. Step 4 will make them look like money.

### Step 2: a second price, and what the two have in common

The price in steps is another type with other fields. What the program needs from both is the same: "what do these units
cost?" and "what are you called?". Write that down as a trait. In `price.rs`, put this above `Flat`:

```rust
/// A way to count what the units of one period cost.
pub trait Price {
    fn cost(&self, units: u32) -> u64;

    fn label(&self) -> String;

    /// One line of the report. Every price gets this method without writing it.
    fn line(&self, units: u32) -> String {
        format!("{units} units cost {}", self.cost(units))
    }
}
```

`cost` and `label` end with a semicolon: a type must bring its own. `line` has a body, a **default** one: a type gets it
for free, and may still write its own.

Replace `impl Flat` and add the second price:

```rust
impl Price for Flat {
    fn cost(&self, units: u32) -> u64 {
        u64::from(self.cents) * u64::from(units)
    }

    fn label(&self) -> String {
        format!("{} for each unit", self.cents)
    }
}

/// One price for the first `limit` units of a period and another for the rest, in cents.
pub struct Steps {
    pub low: u32,
    pub limit: u32,
    pub high: u32,
}

impl Price for Steps {
    fn cost(&self, units: u32) -> u64 {
        let cheap = units.min(self.limit);
        let rest = units - cheap;
        u64::from(self.low) * u64::from(cheap) + u64::from(self.high) * u64::from(rest)
    }

    fn label(&self) -> String {
        format!(
            "{} up to {} units, then {}",
            self.low, self.limit, self.high
        )
    }
}
```

`impl Price for Flat` reads "`Flat` can do what `Price` asks". The methods have no `pub` of their own now: they are as
visible as the trait. `units.min(self.limit)` is the smaller of the two numbers.

In `main.rs`, write `use price::{Flat, Price, Steps};`. The trait has to be there too: without it the compiler does not
see its methods. Then replace `show_cost`:

```rust
fn print_cost<P: Price>(readings: &[Reading], price: &P) {
    println!("{}", price.label());
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            println!("{}: {}", pair[1].day, price.line(units));
        }
    }
}

/// Read a whole number of cents, or units, that is a part of the price `word`.
fn parse_number(text: &str, word: &str) -> Result<u32, AppError> {
    text.parse::<u32>()
        .map_err(|_| AppError::Price(word.to_string()))
}

fn show_cost(path: &str, words: &[String]) -> Result<(), AppError> {
    let readings = load(path)?;
    let word = &words[0];
    let parts: Vec<&str> = word.split('/').collect();
    if parts.len() == 1 {
        let price = Flat {
            cents: parse_number(parts[0], word)?,
        };
        print_cost(&readings, &price);
    } else if parts.len() == 3 {
        let price = Steps {
            low: parse_number(parts[0], word)?,
            limit: parse_number(parts[1], word)?,
            high: parse_number(parts[2], word)?,
        };
        print_cost(&readings, &price);
    } else {
        return Err(AppError::Price(word.clone()));
    }
    Ok(())
}
```

`print_cost` is a **generic** function. Read `<P: Price>` as "for any type `P` that has the trait `Price`". The part
after the colon is a **bound**, and it works in both directions: the caller may pass only a type with that trait, and
the function may do with `price` only what the trait lists. You have seen the same brackets from the other side:
`Vec<Reading>` is the generic `Vec` with one type filled in.

```bash
cargo run -- readings.txt cost 20/100/35
```

```text
20 up to 100 units, then 35
2026-02-28: 140 units cost 3400
2026-03-31: 150 units cost 3750
2026-04-30: 60 units cost 1200
```

### Step 3: several prices in one list

Look at `show_cost`: `print_cost(&readings, &price)` stands there twice. It is tempting to write
`let price = if parts.len() == 1 { Flat { ... } } else { Steps { ... } };` and call it once. The compiler refuses:

```text
error[E0308]: `if` and `else` have incompatible types
```

A variable has one type, and `Flat` and `Steps` are two, with different sizes in memory. A `Vec` has the same rule, and
to compare prices we want a list of them. The way out is to put each price into a box and to say only what it can do:

```rust
/// `26` is a flat price, `20/100/35` is a price in steps.
fn parse_price(word: &str) -> Result<Box<dyn Price>, AppError> {
    let parts: Vec<&str> = word.split('/').collect();
    if parts.len() == 1 {
        return Ok(Box::new(Flat {
            cents: parse_number(parts[0], word)?,
        }));
    }
    if parts.len() == 3 {
        return Ok(Box::new(Steps {
            low: parse_number(parts[0], word)?,
            limit: parse_number(parts[1], word)?,
            high: parse_number(parts[2], word)?,
        }));
    }
    Err(AppError::Price(word.to_string()))
}
```

`Box::new(value)` puts the value on the heap and keeps a pointer to it. All pointers of one kind have the same size, so
`Box<dyn Price>` is **one** type whatever lies inside. `dyn Price` means "some type with the trait `Price`; which one is
found out while the program runs".

Now the rest: the sum for one price, the lines for one price, and the comparison.

```rust
fn total(readings: &[Reading], price: &dyn Price) -> u64 {
    let mut cents = 0;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            cents += price.cost(units);
        }
    }
    cents
}

fn print_cost(readings: &[Reading], price: &dyn Price) {
    println!("{}", price.label());
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            println!("{}: {}", pair[1].day, price.line(units));
        }
    }
    println!("total: {}", total(readings, price));
}

/// One price: a line for each period. Several prices: the total of each and the cheapest.
fn show_cost(path: &str, words: &[String]) -> Result<(), AppError> {
    let readings = load(path)?;
    let mut prices = Vec::new();
    for word in words {
        prices.push(parse_price(word)?);
    }
    if prices.len() == 1 {
        print_cost(&readings, prices[0].as_ref());
        return Ok(());
    }
    let mut best: Option<(u64, String)> = None;
    for price in &prices {
        let money = total(&readings, price.as_ref());
        println!("{}: {money}", price.label());
        let is_cheaper = match &best {
            Some((least, _)) => money < *least,
            None => true,
        };
        if is_cheaper {
            best = Some((money, price.label()));
        }
    }
    if let Some((_, label)) = best {
        println!("cheapest: {label}");
    }
    Ok(())
}
```

`price.as_ref()` borrows what lies in the box, which gives a `&dyn Price`. `(u64, String)` is a **tuple**, two values
that travel together. `least` is borrowed, so `*least` takes the number itself for the comparison.

```bash
cargo run -- readings.txt cost 26 20/100/35
```

```text
26 for each unit: 9100
20 up to 100 units, then 35: 8350
cheapest: 20 up to 100 units, then 35
```

### Step 4: money that looks like money

`8350` is easy to misread, and nothing stops you from adding cents to units: both are numbers. Give money its own type.
In `price.rs`, add `use std::fmt;` at the top, then:

```rust
/// An amount of money in cents, shown as `36.40`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u64);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}
```

- `struct Money(pub u64)` is a struct whose field has no name, only the number `0`: `money.0`.
- `{}` in `println!` is itself a trait: `Display` from the standard library. Write `fmt` once, and `Money` works in
  `println!` and `format!`, and gets `to_string()`. `write!` is `format!` that writes into `f`, and `{:02}` means "at
  least two digits, with a zero in front".
- `#[derive(...)]` asks the compiler to write traits for you: `PartialEq` gives `==`, `PartialOrd` gives `<`, `Debug`
  gives `{:?}`, and `Copy` lets a small value be copied instead of moved.

Let `cost` return `Money`, in the trait and in both types. The bodies become:

```rust
        Money(u64::from(self.cents) * u64::from(units))
```

```rust
        Money(u64::from(self.low) * u64::from(cheap) + u64::from(self.high) * u64::from(rest))
```

Now build, and let the compiler lead you through `main.rs`: it names each place that still treats money as a number.
There are few: `use price::{Flat, Money, Price, Steps};`, then `total` returns `Money` (add up `price.cost(units).0` and
end with `Money(cents)`), and `best` is an `Option<(Money, String)>`. The line `money < *least` stays as it is, because
`Money` has `PartialOrd`.

```bash
cargo run -- readings.txt cost 20/100/35
```

```text
20 up to 100 units, then 35
2026-02-28: 140 units cost 34.00
2026-03-31: 150 units cost 37.50
2026-04-30: 60 units cost 12.00
total: 83.50
```

## 4. Break it

In `price.rs`, delete the whole method `label` from `impl Price for Flat`, and build:

```bash
cargo build
```

```text
error[E0046]: not all trait items implemented, missing: `label`
```

Would the same happen with `line`? No: it has a default body. Put `label` back.

Then, in `total`, change `price: &dyn Price` to `price: dyn Price`. What does a `dyn Price` lack that its pointer has?
Read the first line of the error, and put the `&` back.

## Generic or `dyn`

[Two ways to call a method of a trait](pictures.yaml#dispatch)

- **Generic**, `fn f<P: Price>(price: &P)`: the compiler writes a separate copy of the function for each type you call
  it with. It is fast, and the usual choice when each call has one type.
- **`dyn`**, `&dyn Price` or `Box<dyn Price>`: there is one copy of the function, and the right method is looked up in a
  table while the program runs. Take it when different types share one list, or when the type is known only from the
  input, as here.

> A wall socket does not care whether you plug in a kettle, a lamp or a charger: it only asks that the plug match the
> standard shape. That shape is a trait. A socket made for one appliance is like a generic function filled in with one
> type, while a multi-socket strip holding a lamp and a charger side by side is like `Vec<Box<dyn Trait>>`. Where the
> picture breaks: you can jam a bad adapter into a real socket and trip the breaker, while Rust checks every plug
> before the program runs.

## Short rules

- Begin with a plain struct and methods. Write a trait when a **second** type needs the same treatment.
- Ask only for the traits you use: `T: PartialOrd` if you compare, `T: Display` if you print.
- Give a number with a meaning (money, metres, an id) a type of its own.
- `derive` what the compiler can write. `Display` you write yourself: only you know how it should look for people.

## 5. Your turn

Two tools for them. `Self` inside an `impl` is the type itself, and a function there without `self` is called with
`::`, as in `Parcel::cube(15, 700)`; you have used one, `Vec::new()`. And `a.div_ceil(b)` divides and rounds up:
`7_u32.div_ceil(3)` is 3.

Seven tasks about parcels and those who carry them, in [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p traits -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

The next block of the standard course is "Iterators and closures": what `|pair|` can do, and the units of each month.

Optional: "Traits, deeper" (`+` for your own type, sorting by your own rule, which traits work as `dyn`, `Send` and
`Sync`). Open it when the compiler says that a trait is not "dyn compatible", or that a type is not `Sized`.
