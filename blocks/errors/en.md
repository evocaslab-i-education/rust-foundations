# Error handling

> **You need first:** [Ownership and memory](../ownership/en.md).

Last time the program learned to add a reading to a file. Now somebody opens that file in an editor and damages a line.
The program must say which line, what is wrong with it, and tell a script that it failed.

**In short:** Rust has no exceptions. An operation that can fail **returns** a value that is either the result or the
error, and the compiler does not let you forget to look.

**New here:** `Result`, the `?` operator, your own error `enum`, exit codes.

## 1. Run it

In the course folder:

```bash
cargo run -p errors -- blocks/errors/code/data/damaged.txt
```

```text
error: line 3: `14x0` is not a value
```

The program has ended with the **exit code** 2: a number that a program leaves behind when it ends. 0 means success,
anything else means failure. See it right after the command with `echo $?` (in PowerShell, `echo $LASTEXITCODE`).

## 2. Predict

What will each command print, and with which exit code? Write it down, then run.

```bash
cargo run -p errors -- blocks/errors/code/data/readings.txt
cargo run -p errors -- no-such-file.txt
```

## 3. Build

Go on in your own `meterbook` package. The whole program of each step is in [`code/examples`](code/examples), and that
of the last one is [`code/src/main.rs`](code/src/main.rs). Copy two files to your folder, replacing the old
`readings.txt`: [`code/data/readings.txt`](code/data/readings.txt) and
[`code/data/damaged.txt`](code/data/damaged.txt).

In each step, an item you already have (a function or an `enum` with the same name) is **replaced**, and a new one is
added. What a step does not show stays as it is.

### Step 1: a bad line says why

Until now `parse_line` answered `None`: "no reading". Why, it did not say. `Option` has room for "there is nothing",
not for a reason. The type with room for a reason is `Result<T, E>`: it is either `Ok(value)`, with a value of the type
`T`, or `Err(error)`, with an error of the type `E`. You met it with `parse` and `read_to_string`; now your own
function returns it.

First, the reasons, one variant each, and the words for them:

```rust
/// Why a line is not a reading.
#[derive(Debug, PartialEq)]
enum LineError {
    WrongWords,
    NotANumber(String),
    NotNew(String),
}

fn reason(error: &LineError) -> String {
    match error {
        LineError::WrongWords => "expected a day, a value and maybe the word new".to_string(),
        LineError::NotANumber(word) => format!("`{word}` is not a value"),
        LineError::NotNew(word) => format!("`{word}` should be `new`"),
    }
}
```

`match` on a borrowed `&LineError` hands you borrowed data too: `word` is a `&String`. Now `parse_line`:

```rust
fn parse_line(line: &str) -> Result<Reading, LineError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 {
        if parts[2] != "new" {
            return Err(LineError::NotNew(parts[2].to_string()));
        }
        Kind::NewMeter
    } else {
        return Err(LineError::WrongWords);
    };
    let Ok(value) = parts[1].parse::<u32>() else {
        return Err(LineError::NotANumber(parts[1].to_string()));
    };
    Ok(Reading {
        day: parts[0].to_string(),
        value,
        kind,
    })
}
```

`return Err(...)` leaves the function at once with the error. The two places that call `parse_line` must now look at a
`Result`:

```rust
/// All readings, or `None` when some line is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Option<Vec<Reading>> {
    let mut readings = Vec::new();
    for line in text.lines() {
        match parse_line(line) {
            Ok(reading) => readings.push(reading),
            Err(error) => {
                eprintln!("not a reading: {line}: {}", reason(&error));
                return None;
            }
        }
    }
    Some(readings)
}

/// Add the reading that `words` describe and save the file. `false` when nothing was saved.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> bool {
    let reading = match parse_line(&words.join(" ")) {
        Ok(reading) => reading,
        Err(error) => {
            eprintln!("{}", reason(&error));
            return false;
        }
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
```

```bash
cargo run -- damaged.txt
```

```text
not a reading: 2026-03-31 14x0: `14x0` is not a value
```

```bash
cargo run -- readings.txt add 2026-05-31 sixty
```

```text
`sixty` is not a value
```

> **If you forget to look.** A `Result` that nobody reads gives the warning "unused `Result` that must be used".

### Step 2: which line, and `?`

The message still does not say **where**. And `load` answers `None` both for a missing file and for a bad line. Give
loading its own error type, and add `use std::io;` at the top of the file:

```rust
/// Why the readings could not be loaded.
#[derive(Debug)]
enum AppError {
    Read(io::Error),
    Line(usize, LineError),
}

fn describe(error: &AppError) -> String {
    match error {
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
    }
}
```

A variant can carry two values: `Line(usize, LineError)` holds the line number and the reason. `io::Error` is the error
that file operations of the standard library return.

```rust
/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    let mut readings = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let reading = parse_line(line).map_err(|error| AppError::Line(index + 1, error))?;
        readings.push(reading);
    }
    Ok(readings)
}

fn load(path: &str) -> Result<Vec<Reading>, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Read)?;
    parse_text(&text)
}
```

Three new things here:

- `enumerate()` gives each line together with its position: `(0, first)`, `(1, second)`. People count from 1, so the
  program says `index + 1`.
- `map_err` changes the error and leaves `Ok` as it is. `|error| AppError::Line(index + 1, error)` is a **closure**:
  a small function written in place, with its parameters between the bars. A variant with data is also a function, so
  `map_err(AppError::Read)` needs no closure.
- `?` after a `Result` means: if it is `Ok`, take the value out and go on; if it is `Err`, return that error from
  **this** function now. That is why `load` and `parse_text` themselves must return a `Result`.

`main` receives the error:

```rust
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let path = &args[0];
    let mut readings = match load(path) {
        Ok(readings) => readings,
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            return;
        }
    };
    if args.len() > 1 && !add_and_save(path, &mut readings, &args[2..]) {
        return;
    }
    report(&readings);
}
```

```bash
cargo run -- damaged.txt
```

```text
error: line 3: `14x0` is not a value
```

```bash
cargo run -- no-such-file.txt
```

```text
error: cannot read the file: No such file or directory (os error 2)
```

(The second part of this message comes from the operating system, so on Windows the words differ.)

### Step 3: one error type for the whole program

`add` answers with `Added`, `add_and_save` with `bool`, and both print messages of their own. Let every failure be one
value that travels up to `main`. Replace `AppError` and `describe`:

```rust
/// Everything that can stop the program.
#[derive(Debug)]
enum AppError {
    Usage,
    Read(io::Error),
    Line(usize, LineError),
    Input(LineError),
    WentDown(u32),
    Write(io::Error),
}

fn describe(error: &AppError) -> String {
    match error {
        AppError::Usage => "usage: <file> [add <day> <value> [new]]".to_string(),
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
        AppError::Input(error) => reason(error),
        AppError::WentDown(last) => format!("not added: the last value is already {last}"),
        AppError::Write(cause) => format!("cannot write the file: {cause}"),
    }
}
```

Delete the `enum Added`, and replace `add`:

```rust
/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => {
            readings.push(reading);
            Ok(())
        }
    }
}
```

`Result<(), AppError>` means "nothing to hand back, or an error". `()` is the empty value, and `Ok(())` says "done".

```rust
fn save(path: &str, readings: &[Reading]) -> Result<(), AppError> {
    fs::write(path, to_text(readings)).map_err(AppError::Write)
}

/// Add the reading that `words` describe and save the file.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> Result<(), AppError> {
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}
```

Look at `add_and_save`: three things can go wrong, and each takes one `?`. The work now goes into `run`, and `main`
only reports:

```rust
fn run(args: &[String]) -> Result<(), AppError> {
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..])?;
    }
    report(&readings);
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(error) = run(&args) {
        eprintln!("error: {}", describe(&error));
    }
}
```

```bash
cargo run -- readings.txt add 2026-05-31 60
```

```text
error: not added: the last value is already 65
```

### Step 4: the exit code

A script that runs your program does not read messages, it reads the exit code. Use 2 when what the program was given
is wrong (the person has to fix something), and 1 when the system failed (a disk, a permission). Add
`use std::process::ExitCode;` at the top, then:

```rust
/// 2: what the program was given is wrong. 1: the system failed.
fn exit_code(error: &AppError) -> u8 {
    match error {
        AppError::Usage | AppError::Line(..) | AppError::Input(_) | AppError::WentDown(_) => 2,
        AppError::Read(_) | AppError::Write(_) => 1,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            ExitCode::from(exit_code(&error))
        }
    }
}
```

`|` in a pattern means "or", and `..` in `Line(..)` means "whatever values are inside". `main` may return a value: here
an `ExitCode`, made with `ExitCode::SUCCESS` or `ExitCode::from(2)`.

```bash
cargo run -- damaged.txt
echo $?
```

```text
error: line 3: `14x0` is not a value
2
```

> When you bring a parcel with a broken postcode to the post office, the clerk does not shut the whole branch down (a
> panic): they hand back a clear reason — "bad postcode", which you must fix (exit code 2), or "the scale is broken",
> where the system failed (exit code 1). The `?` operator is like passing that refusal straight back instead of trying
> to weigh an unaddressed box. Where the picture breaks: a clerk can mumble something vague, while a `Result` with
> your own `enum` carries an exact reason and forces the caller to look at it.

## 4. Break it

In `load`, remove `.map_err(AppError::Read)`, so that the line reads `let text = fs::read_to_string(path)?;`, and
build:

```bash
cargo build
```

The first lines of the answer:

```text
error[E0277]: `?` couldn't convert the error to `AppError`
```

`load` promises an `AppError`, but `read_to_string` fails with an `io::Error`. `?` can convert one into the other only
when somebody has written how. Here nobody has, so you say it yourself with `map_err`. (Writing the conversion once is
a topic of "Errors, deeper".) Put `map_err` back.

## A limit on what you read

`read_to_string` reads all that there is. A file of 20 GB, or a program that never stops writing into yours, takes all
the memory, and the system ends your program without a message. Input from outside needs a limit, also when it is a
file.

`take` stops a reader after a number of bytes. Ask for one byte more than you allow: if it arrives, the input is too
large. Without that extra byte a cut file would pass for a whole one.

```rust
use std::io::{self, Read};

/// Read at most `limit` bytes. One byte more is asked for, to tell "just fits" from "too large".
fn read_limited(source: impl Read, limit: u64) -> Result<String, InputError> {
    let mut bytes = Vec::new();
    source
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(InputError::Read)?;
    if u64::try_from(bytes.len()).is_ok_and(|length| length > limit) {
        return Err(InputError::TooLarge(limit));
    }
    String::from_utf8(bytes).map_err(|_| InputError::NotText)
}
```

`source` is anything that can be read: an open file, or `io::stdin().lock()` (then one writes `-` instead of a file
name). Reading one typed line with `read_line` has the same problem and the same cure: put `take` in front of it. The
whole program is in [`code/examples/limit.rs`](code/examples/limit.rs):

```bash
cargo run -q -p errors --example limit -- blocks/errors/code/data/readings.txt
head -c 2000000 /dev/zero | cargo run -q -p errors --example limit -- -
```

The second command (Linux and macOS) sends two million bytes and gets `error: the input is larger than 1048576 bytes`.

## Short rules

- **An expected failure** (a missing file, bad input) is a `Result`. **A panic**, which stops the program with a crash
  report, is for a bug: something that cannot happen. `unwrap()` and `expect("why")` panic on `Err`; they are fine in
  tests, not in the program's logic.
- **A message people can act on** says what failed and on what: the line, the word. Never put a password or a whole
  input file into it, because messages end up in logs.
- **All that comes from outside has a limit**: a file and the standard input, as much as a request.
- **Handle an error once**: return it or report it, not both.

> **Optional.** More helpers: `ok_or` turns an `Option` into a `Result`, `unwrap_or` gives a default, `and_then`
> chains a second step that can fail. `let Ok(value) = ... else { ... };` is the `let ... else` that you know, for a
> `Result`. `?` also works on `Option` inside a function that returns `Option`. A `main` may return
> `Result<(), E>`: an error is then printed in its debugging form and the exit code is 1. `std::process::exit` also
> ends a program, but skips the cleanup of values, so data not yet written can be lost.

## 5. Your turn

One tool for them: `text.split_once(':')` cuts a text at the first `:` and gives `Option<(&str, &str)>`.

Five tasks on another subject, times of day, in [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p errors -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- The next block is "A first web service": the same program answers over the network.
- Optional: "Errors, deeper" (cause chains, `thiserror`, `anyhow`). Open it when an error must keep its cause for the
  log and hide it from the client. It needs "Iterators and closures", so in the standard course it comes after that block.
