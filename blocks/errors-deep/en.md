# Errors, deeper

> **You need first:** [Iterators and closures](../iterators/en.md).

Now there are three flats, each with its own meter and its own file. One of the files is damaged. "invalid digit found in string",
says the program. True, but where? In which file, in which line?

**In short:** each part of the program says only what went wrong *at its own place* and keeps the error that caused it. Together that
is a chain, from the file down to the digit.

**New here:** the trait `Error` with `source`, `From` and `?`, the crates `thiserror` and `anyhow`, `downcast_ref`.

## 1. Run it

```bash
cd blocks/errors-deep/code/data
cargo run -p errors-deep -- flat-1.txt flat-2.txt flat-3.txt
```

```text
flat-1.txt: 3 readings
error: flat-2.txt is damaged: line 2 is wrong: the value is not a number: invalid digit found in string
error: cannot read flat-3.txt: No such file or directory (os error 2)
  is the name right?
```

Now open `flat-2.txt` and find the mistake. You know where to look, but look closely.

## 2. Predict

The second message has four parts, with a colon between each two. Four places in the program wrote them, and none knows the other
three. Which place knows the name of the file? Which knows the number of the line? And who says "invalid digit"?

<details>
<summary>The answers</summary>

| Part | Who says it |
| --- | --- |
| `flat-2.txt is damaged` | the function that opens the file |
| `line 2 is wrong` | the loop over the lines |
| `the value is not a number` | the function that reads one line |
| `invalid digit found in string` | `parse` from the standard library |

And the mistake: the last character of `35l` is a letter, a small L, not the digit 1.

</details>

## 3. Build

Make a small package: `cargo new flats`.

### Step 1: an error with a cause, by hand

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

/// Why one line is not a reading.
#[derive(Debug)]
enum ReadingError {
    TwoWords,
    Value(ParseIntError),
}

impl fmt::Display for ReadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadingError::TwoWords => f.write_str("a day and a value are needed"),
            ReadingError::Value(_) => f.write_str("the value is not a number"),
        }
    }
}

impl Error for ReadingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ReadingError::TwoWords => None,
            ReadingError::Value(cause) => Some(cause),
        }
    }
}
```

- **`Display` is the message for people.** One short sentence, with a small letter and no full stop, because it may stand in the middle
  of a chain.
- **`Error` makes it an error that others can work with.** It asks for `Debug` and `Display`. Its method `source` hands out the cause,
  if there is one. The `dyn Error` you know from the traits: some type that can do what `Error` promises.
- The message of `Value` does not mention the cause. Whoever prints the chain takes it from `source`.

### Step 2: `?` can convert

```rust
impl From<ParseIntError> for ReadingError {
    fn from(cause: ParseIntError) -> ReadingError {
        ReadingError::Value(cause)
    }
}

/// The value of a line such as `2026-01-04 1200`.
fn read_value(line: &str) -> Result<u32, ReadingError> {
    let (_day, value) = line.split_once(' ').ok_or(ReadingError::TwoWords)?;
    let value = value.parse::<u32>()?;
    Ok(value)
}
```

You know `?`: on `Err` it leaves the function. It does one thing more: it calls `From::from` on the error. `parse` fails with a
`ParseIntError`, the function promises a `ReadingError`, and your `From` leads from one to the other. Without it you would write
`.map_err(ReadingError::Value)?`, as you did before.

```bash
cargo run -p errors-deep --example step1
```

```text
1200
a day and a value are needed
the value is not a number
  because: invalid digit found in string
```

### Step 3: let a crate write it

Thirty lines for two cases, and they always look the same. Therefore there is `thiserror`:

```bash
cargo add thiserror@2.0.21
```

```rust
/// Why one line is not a reading.
#[derive(Debug, thiserror::Error)]
enum ReadingError {
    #[error("a day and a value are needed")]
    TwoWords,
    #[error("the value is not a number")]
    Value(#[from] ParseIntError),
}
```

It is the same type as before. `#[error("...")]` becomes `Display`, and `#[from]` becomes both the `From` and the `source`.

The next level adds what only it knows, the number of the line:

```rust
/// Which line is not a reading.
#[derive(Debug, thiserror::Error)]
#[error("line {line} is wrong")]
struct LineError {
    line: usize,
    source: ReadingError,
}
```

A field with the name `source` is the cause without any attribute. `#[from]` would not work here: a `ReadingError` alone does not know
the line, so nobody can turn it into a `LineError` by itself. That is what `map_err` is for:

```rust
/// All values of a text.
fn read_values(text: &str) -> Result<Vec<u32>, LineError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| {
            read_value(line).map_err(|source| LineError {
                line: index + 1,
                source,
            })
        })
        .collect()
}
```

`collect` makes one `Result` of many. It stops at the first `Err`.

### Step 4: `anyhow` for the program

`check` can fail in two ways, with an `io::Error` and with a `LineError`. You could write a third enum. But here nobody asks which case it
is, the error is only shown. For that there is `anyhow`:

```bash
cargo add anyhow@1.0.105
```

```rust
use anyhow::Context;

fn check(path: &str) -> anyhow::Result<usize> {
    let text = fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    let values = read_values(&text).with_context(|| format!("{path} is damaged"))?;
    Ok(values.len())
}
```

- `anyhow::Error` takes in any error that implements `Error` and may go to another thread. `anyhow::Result<usize>` is short for
  `Result<usize, anyhow::Error>`.
- `with_context` puts a new link on top of the chain. The closure runs only if something went wrong.

```rust
/// 2: a file is damaged. 1: the system failed.
fn code_for(error: &anyhow::Error) -> u8 {
    if error.downcast_ref::<LineError>().is_some() {
        2
    } else {
        1
    }
}

fn main() -> ExitCode {
    let mut worst = 0;
    for path in env::args().skip(1) {
        match check(&path) {
            Ok(count) => println!("{path}: {count} readings"),
            Err(error) => {
                eprintln!("error: {error:#}");
                if let Some(cause) = error.downcast_ref::<io::Error>()
                    && cause.kind() == io::ErrorKind::NotFound
                {
                    eprintln!("  is the name right?");
                }
                worst = worst.max(code_for(&error));
            }
        }
    }
    ExitCode::from(worst)
}
```

`{error}` prints only the topmost message, `{error:#}` the whole chain. `downcast_ref` looks for a particular type in it, and the context
on top does not stand in its way. So the program can still tell damaged data (2) from a failure of the system (1).

[Who adds which part of the message](pictures.yaml#chain)

**When to take which?** If the caller may want to `match`, return an enum of your own, with `thiserror` if you like. That is so in
almost every library. If the error will only be shown, as in `main` and around it, take `anyhow`.

> A parcel does not arrive. The shop says "delivery failed". The dispatcher says "the van did not get to the street". The driver says
> "the road is closed". Each tells only their own part, and together you know what to do. Where the picture breaks: people retell and
> change things on the way. `source` hands on the original error itself, so a program can still look at its type.

## 4. Break it

**Say the cause twice.** Change the message to `#[error("the value is not a number: {0}")]`:

```text
error: flat-2.txt is damaged: line 2 is wrong: the value is not a number: invalid digit found in string: invalid digit found in string
```

The cause belongs either in the message or in `source`, never in both.

**Forget the way.** Remove `#[from]`:

```text
error[E0277]: `?` couldn't convert the error to `ReadingError`
...
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

The compiler looked for a `From` and found none. Two ways out: `#[from]`, or `map_err` at this one place.

**Show too little.** In `main`, write `{error}` instead of `{error:#}`:

```text
error: flat-2.txt is damaged
```

Everything is still there, only nobody sees it. If a message ever tells you too little, first look at how it is printed.

## Short rules

- Every level says what failed for *it*, and on what: the file, the line, the key.
- The cause goes into `source`, not into the message as well.
- Your own enum where a caller decides; `anyhow` where the error is only shown.
- Either pass an error on or report it. Whoever does both fills the log with the same thing twice.
- No passwords and no whole files in messages: they end up in logs.
- `Result` is for what can happen (a missing file, a wrong input), a panic for what must not happen (a bug in the program).

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): read a port, give out its cause, sum up lines, print a chain, read settings, add
context to them, and choose an exit code.

```bash
cargo test -p errors-deep -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- `fn main() -> anyhow::Result<()>` works too. An error is then printed with all its causes one below the other, and the exit code
  is 1. A panic gives 101.
- `ok_or_else(|| ...)` is `ok_or` for errors that cost something to build, for example with `format!`.
- `bail!("...")` leaves a function with an `anyhow` error, `ensure!(condition, "...")` does so if the condition does not hold.
- `Box<dyn Error>` can hold any error as well, without a crate, but also without `context`. For threads write
  `Box<dyn Error + Send + Sync>`.
- `std::process::exit` ends the program at once, without tidying up. Prefer to return an `ExitCode` from `main`.
