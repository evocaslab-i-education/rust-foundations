# Idioms and type safety

> **You need first:** [Testing](../testing/en.md).

The program accepts `add 31.12.2026 60` without a word. It is a day, after all, only written in another way. The damage
shows weeks later, in another command. This block moves such mistakes to the front door, and some of them out of the
program altogether: they stop compiling.

**In short:** check input **once**, where it comes in, and keep the result in a type that cannot hold anything wrong.
From there on no function has to ask again.

**New here:** a type of your own around a text or a number (**newtype**), private fields, slice patterns, commands as an
enum, "parse, don't validate".

## 1. Run it

First the damage. In your own `meterbook`, as it was at the end of last time, with a copy of the readings:

```bash
cp readings.txt copy.txt
cargo run -- copy.txt add 31.12.2026 60
cargo run -- copy.txt months
```

With the readings of the course it prints:

```text
2026-01: 62
2026-02: 123
2026-03: 131
2026-04: 33
31.12.2: 19
most in: 2026-03, 2026-02
```

A month called `31.12.2`. No test failed, no error came, and the file is spoiled. Now the program of this block, in the
folder of the course and with a fresh file:

```bash
mkdir -p target
cp blocks/idioms/code/data/readings.txt target/idioms.txt
cargo run -p idioms -- target/idioms.txt add 31.12.2026 60
```

```text
error: `31.12.2026` is not a day, write it as 2026-03-31
```

## 2. Predict

The last reading in the file is `2026-04-26 41`. What does each command answer? Write down three lines, then run them.

```bash
cargo run -p idioms -- target/idioms.txt add 2027-02-29 60
cargo run -p idioms -- target/idioms.txt add 2026-04-26 60
cargo run -p idioms -- no-such-file.txt cost x
```

<details>
<summary>The answers</summary>

```text
error: `2027-02-29` is not a day, write it as 2026-03-31
error: not added: there is already a reading of 2026-04-26
error: `x` is not a price
```

2027 is not a leap year. In the third command two things are wrong, the file and the price. The price is named, because
the program now reads the whole command **before** it touches a file.

</details>

## 3. Build

Go on in your own `meterbook`. The finished library is [`code/src/meterbook.rs`](code/src/meterbook.rs) with
[`day.rs`](code/src/meterbook/day.rs) and [`price.rs`](code/src/meterbook/price.rs) next to it.

### Step 1: a day that is always a day

`day: String` can hold anything: `31.12.2026`, `yesterday`, nothing at all. So give the day a type of its own, in a new
file `src/day.rs`:

```rust
use std::fmt;

/// A day of the calendar, written as `2026-03-31`. The only way to get one is [`Day::parse`].
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Day(String);

impl Day {
    /// `None` when `text` is not written like `2026-03-31`, or when there is no such day.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts[..] else {
            return None;
        };
        let year = number(year, 4)?;
        let month = number(month, 2)?;
        let day = number(day, 2)?;
        if day == 0 || day > days_in(year, month)? {
            return None;
        }
        Some(Self(text.to_string()))
    }

    /// The month of this day, `2026-03`.
    #[must_use]
    pub fn month(&self) -> &str {
        &self.0[..7]
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A number of exactly `length` digits.
fn number(text: &str, length: usize) -> Option<u32> {
    if text.len() != length || !text.chars().all(|sign| sign.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok()
}

fn days_in(year: u32, month: u32) -> Option<u32> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => Some(29),
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        _ => None,
    }
}
```

- `struct Day(String)` is a **newtype**: one value in a wrapper with a name. While the program runs it costs nothing.
- There is no `pub` before `String`. Outside this file nobody can write `Day("whenever".to_string())`; the only door is
  `parse`, and `parse` checks. So whoever holds a `Day` holds a real day.
- `let [year, month, day] = parts[..] else` takes a list apart, if it has exactly three elements.
- `month()` may simply take the first seven bytes. There is no "what if the text is shorter" any more.
- `PartialOrd` compares the texts from left to right. In this form, year first and always two digits, the later day is
  also the greater text.

In `lib.rs` add `pub mod day;` and `use day::Day;`, and change the field to `day: Day`. Now build, and let the errors
lead you: each names a place where some text was taken for a day. In `parse_line`, before the value:

```rust
    let Some(day) = Day::parse(parts[0]) else {
        return Err(LineError::NotADay(parts[0].to_string()));
    };
```

`LineError` gets the variant `NotADay(String)`, and `reason` a text for it. `highest` and `uses` return `&Day` instead of
`&str`; `.as_str()` disappears there. And `by_month` loses its emergency exit:

```rust
        *months.entry(day.month()).or_insert(0) += units;
```

Days can now be compared, so one more rule costs a single line. In `add`, as the first arm:

```rust
        Some(last) if reading.day <= last.day => Err(AppError::NotLater(last.day.clone())),
```

(with the new variant `NotLater(Day)` in `AppError`, a text in `describe` and code 2.)

Your tests write days as `a` and `b`. They fail now, and they are right to: that is no longer a day. Give them real ones.
One test you can delete, the one about a day that is too short. What it guarded against cannot happen any more.

### Step 2: numbers that cannot be swapped

```rust
pub struct Steps {
    pub low: u32,
    pub limit: u32,
    pub high: u32,
}
```

Two of these are cents and one is units, but for the compiler all three are the same. Whoever swaps `limit` and `high`
gets a wrong bill and no error. In `price.rs` there is `Money` already; give the units a name as well:

```rust
/// How much was used between two readings.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Units(pub u32);
```

```rust
pub struct Steps {
    pub low: Money,
    pub limit: Units,
    pub high: Money,
}
```

`Flat` gets `pub each: Money`, and `cost` and `line` take `units: Units`. Inside, `.0` gives the plain number:

```rust
    fn cost(&self, units: Units) -> Money {
        let cheap = units.0.min(self.limit.0);
        let rest = units.0 - cheap;
        Money(self.low.0 * u64::from(cheap) + self.high.0 * u64::from(rest))
    }
```

Here the field **is** `pub`: every number is a possible amount, so there is nothing to check. The name alone does the
work. `parse_price` now takes the word apart the same way as `Day::parse`:

```rust
    let parts: Vec<&str> = word.split('/').collect();
    match parts[..] {
        [each] => Ok(Box::new(Flat {
            each: Money(parse_number(each, word)?.into()),
        })),
        [low, limit, high] => Ok(Box::new(Steps {
            low: Money(parse_number(low, word)?.into()),
            limit: Units(parse_number(limit, word)?),
            high: Money(parse_number(high, word)?.into()),
        })),
        _ => Err(AppError::Price(word.to_string())),
    }
```

`.into()` turns the `u32` into the `u64` that `Money` holds.

### Step 3: the command as a value

`run` has grown a condition for each command: `args.len() > 2 && args[1] == "cost"`, `args.len() == 2 && ...`. Do with the
command what you did with the day: read it once and get a value that is right.

```rust
/// What the user wants, with everything it needs already checked.
enum Command {
    Report,
    Add(Reading),
    Cost(Vec<Box<dyn Price>>),
    Months,
}

/// Turn the words after the file name into a command. What is wrong is refused here.
fn parse_command(words: &[String], clock: &dyn Clock) -> Result<Command, AppError> {
    let Some((name, rest)) = words.split_first() else {
        return Ok(Command::Report);
    };
    match name.as_str() {
        "add" => Ok(Command::Add(parse_reading(rest, clock)?)),
        "cost" if !rest.is_empty() => {
            let prices: Result<Vec<_>, AppError> =
                rest.iter().map(|word| parse_price(word)).collect();
            Ok(Command::Cost(prices?))
        }
        "months" if rest.is_empty() => Ok(Command::Months),
        _ => Err(AppError::Usage),
    }
}
```

`parse_reading` is the first half of the old `add_and_save`:

```rust
/// The reading that `words` describe. The word `today` stands for the day.
fn parse_reading(words: &[String], clock: &dyn Clock) -> Result<Reading, AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    parse_line(&words.join(" ")).map_err(AppError::Input)
}
```

And `run` can be read aloud:

```rust
pub fn run(args: &[String], clock: &dyn Clock) -> Result<Vec<String>, AppError> {
    let Some((path, words)) = args.split_first() else {
        return Err(AppError::Usage);
    };
    let command = parse_command(words, clock)?;
    let mut readings = load(path)?;
    match command {
        Command::Report => Ok(report(&readings)),
        Command::Add(reading) => {
            add(&mut readings, reading)?;
            save(path, &readings)?;
            Ok(report(&readings))
        }
        Command::Cost(prices) => Ok(show_cost(&readings, &prices)),
        Command::Months => Ok(show_months(&readings)),
    }
}
```

`show_cost(readings: &[Reading], prices: &[Box<dyn Price>])` and `show_months(readings: &[Reading])` now return a plain
`Vec<String>`. They lost their `Result`, because nothing can go wrong there any more. That is the reward: the errors have
moved to the edge, and the inside has become simple. The idea is called **parse, don't validate**: do not only look
whether the input is good, but turn it into a type that proves it.

> At a coat check you show your coat once and get a number. Later nobody asks whether the coat is yours; the number is
> the proof. `Day` is such a number: you can only have it if somebody has looked. Where the picture breaks: a number can
> be forged, while the compiler lets nobody past a private field.

## 4. Break it

Try to get around the check. In `parse_line`, write

```rust
    let day = Day(parts[0].to_string());
```

```text
error[E0423]: cannot initialize a tuple struct which contains private fields
```

It does not matter how much of a hurry somebody is in: in this file there is no way past `parse`. Undo it, and then
delete the line `Command::Months => ...` in `run`:

```text
error[E0004]: non-exhaustive patterns: `Command::Months` not covered
```

With the old chain of `if`s a forgotten command would have gone unnoticed. That is why there is no `_` arm in this
`match`: when you add a command, the compiler shows you every place that must know about it. Undo this too.

## Short rules

- Text from outside (arguments, files, requests) becomes a type of your own **at the edge**. The inside works with these
  types only.
- Private field and `parse`, when not every value is allowed. Public field, when only the name matters.
- States that exclude each other belong in an `enum`, with the data that each one needs. Three `bool`s allow eight
  combinations, and most of them make no sense.
- In a `match` on your own enum, name all variants instead of writing `_`.
- Do not wrap everything. A newtype is worth it when a mix-up is likely and expensive: ids, units, money, checked text.
  An index in a loop may stay a `usize`.

Often the type exists already: a crate for dates has a better `Day` than ours. Look for one before you write your own.

## 5. Your turn

Five tasks about a cinema, in [`code/src/lib.rs`](code/src/lib.rs): an e-mail address, a seat, a refund, a booking with
three states, and the commands of the person at the counter.

```bash
cargo test -p idioms -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

Optional: "Idioms, deeper" (states that the compiler checks, builders, moving a value out of `&mut`, `impl Trait`, and
what a library needs that others build on). Open it when somebody else is going to call your code.
