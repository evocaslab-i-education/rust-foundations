# Testing

> **You need first:** [Iterators and closures](../iterators/en.md).

The program can do a lot by now: read, check, add, save, count money. Whenever you change one thing, something else may
break without a word. You will not try every command by hand each time. This block gives the program tests that notice.

**In short:** the rules move into a **library** that prints nothing and does not know the time. Small tests check one
rule from the inside; a few big ones use the program from the outside, with a file and a clock that the test chooses.

**New here:** library and program in one package, `pub`, a table of cases, tests in `tests/`, a fake clock, examples in
comments that run as tests.

## 1. Run it

In the course folder:

```bash
mkdir -p target
cp blocks/testing/code/data/readings.txt target/tests.txt
cargo run -p testing -- target/tests.txt add today 60
```

The last period ends **today**; for me it was

```text
2026-04-26 .. 2026-12-26: used 19
```

For you it is another day. So how do you test a program that answers differently every day? First its tests:

```bash
cargo test -p testing
```

```text
running 13 tests
test meterbook::price::tests::money_always_has_two_digits_after_the_point ... ok
...
running 3 tests
test a_refused_reading_leaves_the_file_alone ... ok
test add_today_takes_the_day_from_the_clock ... ok
test the_program_reports_a_missing_file ... ok
```

There are several groups: tests inside the library, tests in the folder `tests/`, and examples from comments. The six
`ignored` ones are your exercises.

## 2. Predict

Open [`code/src/meterbook.rs`](code/src/meterbook.rs) and break a rule on purpose: in `highest`, change `units > most`
to `units >= most`. The program still builds, and its output for our file stays the same.

Will a test fail? Which one, judging by its name? Write it down, then run `cargo test -p testing` again.

<details>
<summary>What happens</summary>

`the_first_of_equal_periods_is_the_highest` fails, and it alone. With `>=` the **last** of two equal periods wins, and in
our file no two highest ones are equal, so by hand you would never have noticed.

</details>

Change it back. This is how you find out whether a test is worth anything: break the rule and see if it says so.

## 3. Build

Go on in your own `meterbook` package. The finished program is [`code/src/main.rs`](code/src/main.rs) with the library
[`code/src/meterbook.rs`](code/src/meterbook.rs), and the program after step 1 is in
[`code/examples`](code/examples/step1/main.rs).

### Step 1: give back lines, print in one place

A test cannot look at the screen, but it can look at a value. So the functions stop printing and return lines:

```rust
fn report(readings: &[Reading]) -> Vec<String> {
    let mut lines: Vec<String> = readings
        .windows(2)
        .map(|pair| {
            let text = match use_between(&pair[0], &pair[1]) {
                Use::Units(units) => format!("used {units}"),
                Use::NewMeter => "new meter".to_string(),
                Use::WentDown => "the reading went down".to_string(),
            };
            format!("{} .. {}: {text}", pair[0].day, pair[1].day)
        })
        .collect();
    lines.push(match highest(readings) {
        Some((day, units)) => format!("highest: {units} units, up to {day}"),
        None => "nothing to compare yet".to_string(),
    });
    lines
}
```

`print_cost` gets a new name, because it does not print any more:

```rust
fn cost_lines(readings: &[Reading], price: &dyn Price) -> Vec<String> {
    let mut lines = vec![price.label()];
    for (day, units) in uses(readings) {
        lines.push(format!("{day}: {}", price.line(units)));
    }
    lines.push(format!("total: {}", total(readings, price)));
    lines
}
```

Now do the same with `show_cost` and `show_months` yourself. Both return `Result<Vec<String>, AppError>`: start with an
empty `lines`, turn each `println!(...)` into `lines.push(format!(...))`, and end with `Ok(lines)`.

`run` hands the lines on. Change its first line and its end:

```rust
fn run(args: &[String]) -> Result<Vec<String>, AppError> {
```

```rust
    Ok(report(&readings))
```

and only `main` prints. Its first arm becomes:

```rust
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
```

An old test compares the whole result of `run(&[])`; now it takes only the error out:
`run(&[]).err().map(|error| exit_code(&error))` is `Some(2)`. The output of every command stays what it was.

### Step 2: a library and a thin program

A package may have both: `src/lib.rs` is the library, `src/main.rs` the program that uses it. The library carries the
name of the package.

1. Rename `src/main.rs` to `src/lib.rs`. `price.rs` stays where it is.
2. Cut `main` out of `lib.rs`, and the `use` lines for `env` and `ExitCode` with it.
3. Create a new, short `src/main.rs` with `main` and this at the top:

```rust
use std::env;
use std::process::ExitCode;

use meterbook::{describe, exit_code, run};
```

Build. The compiler says that `describe`, `exit_code` and `run` are **private**: a library shows only what is marked
`pub`. Write `pub` before these three functions, before `enum AppError` and `enum LineError` (they are a part of what
`run` returns), and before `mod price;`. Everything else stays hidden, and you may rename it any time without breaking
anyone.

### Step 3: a table of cases

`use_between` holds the main rule of the program, and it has four cases. Four copies of a test would hide what differs,
so put the cases into a list. In `mod tests` of `lib.rs`:

```rust
    #[test]
    fn a_difference_has_one_of_three_meanings() -> Result<(), AppError> {
        let cases = [
            ("a 10\nb 15\n", Use::Units(5)),
            ("a 10\nb 10\n", Use::Units(0)),
            ("a 10\nb 9\n", Use::WentDown),
            ("a 10\nb 3 new\n", Use::NewMeter),
        ];
        for (text, expected) in cases {
            let readings = parse_text(text)?;
            assert_eq!(
                use_between(&readings[0], &readings[1]),
                expected,
                "text {text:?}"
            );
        }
        Ok(())
    }
```

- The text at the end of `assert_eq!` is printed when the case fails. Without it you would not know **which** row it was.
- A test may return a `Result`, so `?` works in it. An `Err` fails the test.
- The name says the rule, not the function. When it fails, the name alone tells you what is broken.
- Add what the test needs to the `use super::{...}` line above.

Look at the edges: 0 units and one unit less are both here. Most mistakes live at such borders.

### Step 4: the clock comes from outside

We want `add today 60`. But a test that asks the real clock would need a new answer every day. So the library does not
ask the computer; it asks **whoever it was given**. In `lib.rs`:

```rust
/// Where the day comes from.
pub trait Clock {
    /// Today, written as `2026-03-31`.
    fn today(&self) -> String;
}

/// Add the reading that `words` describe and save the file. The word `today` stands for the day.
fn add_and_save(
    path: &str,
    readings: &mut Vec<Reading>,
    words: &[String],
    clock: &dyn Clock,
) -> Result<(), AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}
```

`run` gets the same second parameter, `clock: &dyn Clock`, and passes it on: `&args[2..], clock`. Remove the `run(&[])`
line from `a_missing_file_has_exit_code_1` in `lib.rs` (and `run` from `use super::{...}`): step 5 tests `run` from the
outside, with a fake clock.

The real clock belongs to the program. The standard library does not know calendar days, so take a crate:

```bash
cargo add jiff@1.1.1
```

In `main.rs`, add `Clock` to the names from `meterbook`, and then:

```rust
/// The clock of this computer.
struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> String {
        jiff::ZonedDateTime::now().date().to_string()
    }
}
```

`main` calls `run(&args, &SystemClock)`. Try it with your file: `cargo run -- readings.txt add today 60`.

### Step 5: the whole program, from the outside

Make a folder `tests` next to `src`, and in it a file `program.rs`. Each file there is a program of its own that uses
your library like a stranger: it sees only what is `pub`.

```rust
use std::fs;
use std::process::Command;

use meterbook::{Clock, exit_code, run};
```

```rust
/// A clock that always shows the same day.
struct FixedClock;

impl Clock for FixedClock {
    fn today(&self) -> String {
        "2026-05-01".to_string()
    }
}

/// Write a file for one test and return its path. Tests run at the same time: give each its own name.
fn new_file(name: &str, text: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    fs::write(&path, text).expect("the test can write its file");
    path
}

/// The arguments as `run` wants them.
fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

#[test]
fn add_today_takes_the_day_from_the_clock() {
    let path = new_file("today.txt", "2026-04-26 100\n");
    let lines = run(&args(&[&path, "add", "today", "140"]), &FixedClock).unwrap_or_default();
    assert_eq!(
        lines,
        [
            "2026-04-26 .. 2026-05-01: used 40",
            "highest: 40 units, up to 2026-05-01"
        ]
    );
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n2026-05-01 140\n");
}
```

- `FixedClock` is a **fake**: it stands in for the real thing and always answers the same. For the test it is May the
  first, for ever.
- `CARGO_TARGET_TMPDIR` is a folder that Cargo makes for such tests. `env!` puts its path into the program while
  building.
- `expect` stops the test with your message when something fails. In a test that is right: without its file it has
  nothing to check. In the program itself you would return an error.

The next one is more important than it looks, because it checks what must **not** happen:

```rust
#[test]
fn a_refused_reading_leaves_the_file_alone() {
    let path = new_file("refused.txt", "2026-04-26 100\n");
    let error = run(&args(&[&path, "add", "today", "90"]), &FixedClock).err();
    assert_eq!(error.map(|error| exit_code(&error)), Some(2));
    let saved = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(saved, "2026-04-26 100\n");
}
```

And one test starts the finished program, as a terminal would. Only this one can see the exit code and where the text
goes:

```rust
#[test]
fn the_program_reports_a_missing_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_meterbook"))
        .arg("no-such-file.txt")
        .output()
        .expect("the program starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty(), "errors do not go to stdout");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.starts_with("error: cannot read the file"), "{said}");
}
```

`CARGO_BIN_EXE_meterbook` is the path of your built program; the last word is its name. Now run `cargo test`.

> In a flight simulator the instructor sets the storm and the hour, and the pilot trains the same landing ten times.
> Nobody waits for bad weather. `FixedClock` is such a storm on order. Where the picture breaks: a simulator is built to
> be as real as possible, while a fake is as simple as possible. It says nothing about the real clock; that one you try
> for yourself, once.

## 4. Break it

In `tests/program.rs`, try to reach a function that is not `pub`:

```rust
use meterbook::use_between;
```

```text
error[E0603]: function `use_between` is private
```

That is no obstacle but a signal. Either the rule can be checked through `run`, or its test belongs inside the library,
in `mod tests`, where `use super::...` sees private items too. Do not write `pub` only for a test. Delete the line.

## Short rules

- Many small tests of the rules in `mod tests`, a few of the whole program in `tests/`. The small ones are fast and say
  exactly what broke; the big ones show that the parts fit together.
- Test what the program promises, not how it does it. Then you can rewrite the inside, and the tests stay.
- Found a mistake? First write the test that fails because of it, then repair it. It cannot come back unnoticed.
- What gives a different answer each time (clock, network, chance) comes in from outside: as a value when one is enough,
  as a trait when the code decides whether and when to ask.
- Tests run **at the same time**. Two that write the same file fail now and then, which is worse than always.

Useful: `cargo test today` runs only tests with `today` in the name. `cargo test -- --nocapture` also shows what
passing tests print.

> **Optional: examples that cannot go stale.** A code block in a `///` comment of a library is a test as well; it is
> called a **doc test**. Above `Money` in [`price.rs`](code/src/meterbook/price.rs) there is one. If `Money` changes and
> the example does not, `cargo test` fails.

## 5. Your turn

Six functions in [`code/src/lib.rs`](code/src/lib.rs), about texts, a shop and pages. This time read their tests first,
in [`code/tests/exercises.rs`](code/tests/exercises.rs): there you find tables, a fixed clock and a fake that writes down
what it was told. In exercise 5 one test checks a **rule** on 500 made-up texts instead of an example.

```bash
cargo test -p testing -- --ignored
```

Then do the opposite: choose one solved exercise, break it in a small way, and see whether a test notices.

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

Optional: "Tooling" (features, workspaces, checks of your dependencies, and libraries that invent the test cases for
you). Open it when your program gets its first bigger dependencies.
