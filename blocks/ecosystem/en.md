# Ecosystem: work that others have done

> **You need first:** [Idioms and type safety](../idioms/en.md).

Somebody wants your readings in a spreadsheet, somebody else wants them as JSON, and a third person asks how much was used *per
day*. You could write all of that yourself: arguments, help text, JSON, the calendar with its leap years. Others have already
done it, and better than one can on an evening.

**In short:** a *crate* is a library that somebody maintains. You describe with types what you want, and the crate does the work.
But from now on its code is part of your program, so choose with care.

**New here:** how to choose a crate, `clap` for command lines, `jiff` for the calendar, `serde_json`, optional features of a crate.

## 1. Run it

```bash
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --from 2026-03-15 --format json
cargo run -p ecosystem -- --help
```

The first one ends with these lines (the meter was changed at the end of March, so nobody knows what was used then):

```text
15 Mar, 14 days: 2.6 a day
29 Mar, 14 days: unknown
12 Apr, 14 days: 2.4 a day
```

Read the help text too. Nobody wrote it by hand.

## 2. Predict

What does the program say to each of these? For each one, also guess: who notices the mistake, your code or a crate?

```bash
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --form json
cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --from 2026-02-30
cargo run -p ecosystem -- no-such-file.txt
```

<details>
<summary>The answers</summary>

```text
error: unexpected argument '--form' found

  tip: a similar argument exists: '--from'
```

```text
error: invalid value '2026-02-30' for '--from <FROM>': parsed date is not valid: parameter 'day' for `2026-02` is invalid, must be in range `1..=28`
```

```text
error: cannot read the file: No such file or directory (os error 2)
```

The first is `clap`'s work. In the second one two crates work together: `clap` asks `jiff` to read the day. Only the third message
is yours.

</details>

## 3. Build

### Step 1: choose a crate

Search on [crates.io](https://crates.io), and before you add anything, look at five things:

1. Do you need it? Twenty lines of your own are often better than a stranger's library.
2. When was the last release, and does anybody answer questions?
3. Who uses it?
4. How good are its pages on [docs.rs](https://docs.rs)?
5. What does it bring along, and may you use it (the license)?

The fifth is easy to underrate. `cargo tree` shows it: `serde_json` comes to 5 crates including itself, `clap` with `derive` to 17. All of them are
compiled, and all of them run with the rights of your program.

In your `meterbook`:

```bash
cargo add clap@4.6.10 --features derive
cargo add jiff@1.1.1 --features serde
cargo add serde@1.0.230 --features derive
cargo add serde_json@1.0.157
```

`jiff` you have already; now it gets one more *feature*. A feature is a part of a crate that is compiled only if somebody asks for it.

### Step 2: the command line as a type

The export becomes a program of its own beside the first one: the file `src/bin/export.rs`. Now the package has two programs, so tell
Cargo which one `cargo run` means. In `Cargo.toml`, below `[package]`:

```toml
default-run = "meterbook"
```

`export.rs` begins with what the user can type:

```rust
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use meterbook::{Kind, Reading, describe, load};
use jiff::civil::Date;
use serde::Serialize;

/// Export the readings of a meter, one entry for each period between two readings.
#[derive(Debug, Parser)]
struct Cli {
    /// The file with the readings
    file: PathBuf,
    /// Leave out periods that begin before this day, for example 2026-03-01
    #[arg(long)]
    from: Option<Date>,
    /// How to write the result
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
}

#[derive(Debug, Clone, Copy, PartialEq, ValueEnum)]
enum Format {
    /// Lines for people
    Text,
    /// For other programs
    Json,
    /// For a spreadsheet
    Csv,
}
```

- **The types decide.** `PathBuf` has to be given, `Option<Date>` need not be. `Date` accepts only days that exist. An enum with
  `ValueEnum` accepts only its own names.
- `#[arg(long)]` makes `--from` out of the field `from`. Without it a field is found by its place, as `file` is.
- **The comments with `///` become the help text.** Now they are read by users too.

You wrote all of this by hand before, and it was good to see how it works. With the third option it stops being fun.

### Step 3: count days

The library has to let the new program in: in `lib.rs`, make `Kind`, `Reading` with its three fields, and `load` public (`pub`).

```rust
/// What was used between two readings.
#[derive(Debug, PartialEq, Serialize)]
struct Period {
    from: Date,
    to: Date,
    days: i32,
    /// `None` when the meter was changed or went down: then nobody knows.
    #[serde(skip_serializing_if = "Option::is_none")]
    units: Option<u32>,
}

impl Period {
    fn between(previous: &Reading, next: &Reading) -> Result<Period, jiff::Error> {
        let from: Date = previous.day.to_string().parse()?;
        let to: Date = next.day.to_string().parse()?;
        let units = match next.kind {
            Kind::NewMeter => None,
            Kind::Ordinary => next.value.checked_sub(previous.value),
        };
        Ok(Period {
            from,
            to,
            days: from.until(to)?.get_days(),
            units,
        })
    }

    /// The average, if there is one: not for a new meter, and not for two readings of one day.
    fn per_day(&self) -> Option<f64> {
        self.units
            .filter(|_| self.days > 0)
            .map(|units| f64::from(units) / f64::from(self.days))
    }
}
```

How many days are between 15 February and 1 March? 14, or 15 in a leap year. `until` knows. A calendar looks simple and is not: never
calculate with "a month has 30 days".

A `Date` is a day in the calendar and has no time zone. If you need a moment ("when did the request arrive?"), take `jiff::Timestamp`,
store that, and choose the time zone only when you show it.

```rust
fn periods(readings: &[Reading], from: Option<Date>) -> Result<Vec<Period>, jiff::Error> {
    let mut periods = readings
        .windows(2)
        .map(|pair| Period::between(&pair[0], &pair[1]))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(first) = from {
        periods.retain(|period| period.from >= first);
    }
    Ok(periods)
}
```

`from` can be compared with `>=`, because `jiff` implemented `PartialOrd` for `Date`. `retain` keeps the entries for which the closure says
`true`.

### Step 4: three forms

```rust
fn write_text(periods: &[Period]) -> String {
    periods
        .iter()
        .map(|period| {
            let from = period.from.strftime("%d %b");
            let days = period.days;
            match period.per_day() {
                Some(units) => format!("{from}, {days} days: {units:.1} a day\n"),
                None => format!("{from}, {days} days: unknown\n"),
            }
        })
        .collect()
}

fn write_csv(periods: &[Period]) -> String {
    let mut lines = vec!["from,to,days,units".to_string()];
    for period in periods {
        let units = period
            .units
            .map_or(String::new(), |units| units.to_string());
        lines.push(format!(
            "{},{},{},{units}",
            period.from, period.to, period.days
        ));
    }
    lines.join("\n") + "\n"
}
```

For JSON there is almost nothing to write. `#[derive(Serialize)]` from `serde` tells how a `Period` is built up, and `serde_json` turns that
into text. Even the dates write themselves, thanks to the
feature `serde` of `jiff`. `skip_serializing_if` leaves out a field with nothing in it.

CSV is written by hand here, and that is all right as long as there are only numbers and days in it. As soon as a text with a comma or
a quotation mark can appear, take the crate `csv`.

```rust
fn run(cli: &Cli) -> Result<String, String> {
    let readings = load(&cli.file.to_string_lossy()).map_err(|error| describe(&error))?;
    let periods = periods(&readings, cli.from).map_err(|error| error.to_string())?;
    match cli.format {
        Format::Text => Ok(write_text(&periods)),
        Format::Csv => Ok(write_csv(&periods)),
        Format::Json => serde_json::to_string_pretty(&periods)
            .map(|json| json + "\n")
            .map_err(|error| error.to_string()),
    }
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
```

`Cli::parse()` reads the arguments. If they are wrong, or if somebody asks for `--help`, it prints the text and ends the program itself.
In a test `Cli::try_parse_from([...])` gives you a `Result` instead.

```bash
cargo run --bin export -- readings.txt --format csv
```

> You do not build a toaster for your kitchen, you buy one: you look at who made it, read the manual and measure the shelf. Where the
> picture breaks: a toaster that you do not use just stands there. Each crate in your program is compiled and runs with all the
> rights you have, and it has to be kept up to date.

## 4. Break it

**Take the feature away.** In `Cargo.toml`, remove `serde` from the features of `jiff`:

```text
error[E0277]: the trait bound `jiff::civil::Date: serde::Serialize` is not satisfied
  = note: for types from other crates check whether the crate offers a `serde` feature flag
```

You will see this error often, and it does not mean that your code is wrong. The compiler even says what to look for.

**Ask for short names.** Write `#[arg(short, long)]` for both `from` and `format`. It compiles, and then:

```text
Command ecosystem: Short option names must be unique for each argument, but '-f' is in use by both 'from' and 'format'
```

Some mistakes a crate finds only when the program runs. Therefore there is this small test, and it belongs to every program with
`clap` (with `use clap::CommandFactory;`):

```rust
#[test]
fn the_command_line_is_well_formed() {
    Cli::command().debug_assert();
}
```

## Short rules

- First ask whether you need the crate, then whether it is well kept.
- Switch on only the features that you use. `cargo tree` shows what came along.
- Commit `Cargo.lock`, so that every machine builds the same versions.
- Never write a calendar, a JSON reader or cryptography yourself.
- To measure how long something takes, use `std::time::Instant`: it never goes back. The clock on the wall can be set.
- `HashMap` has no order. Where order matters, use `BTreeMap` or sort.
- Input from outside goes into your own types at the edge. Refuse unknown fields in settings (`deny_unknown_fields`), so that a typing
  mistake shows.

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): count words, read a duration such as `1h30m`, take tasks out of JSON, calculate
with days and with months of different length, build settings in layers, and draw winners at random. For some you have to look into the
documentation of a crate. That is part of the task.

```bash
cargo test -p ecosystem -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- Names with `!`, such as `println!`, are *macros*: they write code before the types are checked. With `macro_rules!` you can write
  your own. Do so only when a function cannot do it, for example with any number of arguments.
- `rand::rng()` gives random numbers for games and draws. The same `StdRng::seed_from_u64(7)` always gives the same row, which is good
  for tests and unusable for secrets.
- For complicated texts there are parser libraries, for example `winnow`. For a few words `split_whitespace` and `split_once` are enough.
