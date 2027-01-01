# Capstone project

> **You need first:** [Ecosystem](../ecosystem/en.md), [Idioms and type safety](../idioms/en.md).

Now comes a program of your own: from the idea to the day you show it to others. Nobody gives you the steps any more, and that is the
hard part. So you first watch a small project grow from nothing, and then you do the same with yours.

**In short:** one thin path through the whole program first, with a test. Then one action after the other. Then everything that can go
wrong.

**New here:** cutting an idea down to size, a walking skeleton, milestones, reviewing your own code.

Our estimate, not measured yet: an hour for the build at the beginning, ten for your own project.

## 1. Run it

You lend your things and forget to whom. The example remembers:

```bash
cargo run -q -p capstone -- lent.json lend drill Ira
cargo run -q -p capstone -- lent.json lend tent Oleh
cargo run -q -p capstone -- lent.json lend drill Marta
cargo run -q -p capstone -- lent.json list
cargo run -q -p capstone -- lent.json back drill
```

```text
drill is with Ira now
tent is with Oleh now
error: drill is out already: Ira has it
drill: Ira
tent: Oleh
drill is back from Ira
```

## 2. Predict

1. You type `back drill` once more. What does the program say?
2. Somebody has cut off half of `lent.json`. You type `lend saw Ira`. What should happen, and what must not happen?

<details>
<summary>The answers</summary>

1. `error: drill is not lent to anybody`.
2. The program should say that the file is damaged and leave it alone. It must not begin with an empty list and write it over the
   old one. In part 4 you see how easily that happens.

</details>

Delete `lent.json` before you go on.

## 3. Build

`cargo new lent`, and five milestones. Your own project will have the same five.

### Step 1: the idea, on half a page

Before any code, write three things into `README.md`:

```markdown
Who has my things?

For: me. I lend tools to neighbours and forget to whom.
It can: lend a thing, take it back, list what is out.
It will not: send reminders, know dates, serve several users.
```

The last line is the most important one. Each "it will not" is a week that you save. Three actions are enough. If yours sounds like "a shop
with accounts, payments and an app", take one corner of it: the stock list.

### Step 2: the walking skeleton

Now the thinnest program that goes all the way: from the words of the user through a rule to an answer. One action, nothing saved yet:

```rust
use std::env;

/// What the user asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Lend { thing: String, to: String },
}

/// From words to a request: the only place that looks at raw input.
fn parse(args: &[&str]) -> Option<Request> {
    match args {
        ["lend", thing, to] => Some(Request::Lend {
            thing: thing.to_string(),
            to: to.to_string(),
        }),
        _ => None,
    }
}

/// The rules. No terminal here.
fn apply(request: &Request) -> String {
    match request {
        Request::Lend { thing, to } => format!("{thing} is with {to} now"),
    }
}

/// One whole use.
fn run(args: &[&str]) -> String {
    match parse(args) {
        Some(request) => apply(&request),
        None => "usage: lend <thing> <to>".to_string(),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    println!("{}", run(&args));
}
```

Try it with `cargo run -- lend drill Ira`. It can do almost nothing, but it has the shape that the finished program will have:

- **`parse`** turns text into a `Request`. It is the only place that looks at raw input.
- **`apply`** holds the rules. It reads no file and prints nothing.
- **`run`** is one whole use. It returns the answer, so a test can look at it.
- **`main`** connects it to the real terminal.

```rust
#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn a_whole_use() {
        assert_eq!(run(&["lend", "drill", "Ira"]), "drill is with Ira now");
        assert_eq!(run(&["lend"]), "usage: lend <thing> <to>");
    }
}
```

Make your first commit here. From now on the program works *every day*, and each day it can do a little more.

`cargo new` has already made the folder a Git repository, so two commands are enough:

```bash
git add .
git commit -m "The walking skeleton"
```

[The shape of the program](pictures.yaml#shape)

> Before you build a bridge over a stream, you lay one plank from bank to bank and walk across. Now you know that you can get over at this
> place. Only then come the railings. Where the picture breaks: the plank is taken away at the end. The skeleton stays and becomes the
> program.

### Step 3: the core, one action after the other

`cargo add serde --features derive`, `cargo add serde_json thiserror`. The types grow first. They say what there is, what one can ask for and
in which ways the program says no:

```rust
use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use serde::{Deserialize, Serialize};

/// A thing that somebody else has now.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Loan {
    thing: String,
    to: String,
}

/// What the user asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Lend(Loan),
    Back(String),
    List,
}

/// Every way in which this program says no.
#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("usage: <file> lend <thing> <to> | back <thing> | list")]
    Usage,
    #[error("a name is empty")]
    EmptyName,
    #[error("{0} is out already: {1} has it")]
    AlreadyOut(String, String),
    #[error("{0} is not lent to anybody")]
    NotOut(String),
    #[error("{0}: {1}")]
    File(String, io::Error),
    #[error("{0} is damaged, nothing was changed: {1}")]
    Damaged(String, serde_json::Error),
}
```

`parse` checks what comes from outside. After it no name is empty any more, and no rule has to ask again:

```rust
/// Text from outside, checked: a name with something in it.
fn name(text: &str) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::EmptyName);
    }
    Ok(text.to_string())
}

/// From words to a request: the only place that looks at raw input.
fn parse(args: &[&str]) -> Result<Request, AppError> {
    match args {
        ["lend", thing, to] => Ok(Request::Lend(Loan {
            thing: name(thing)?,
            to: name(to)?,
        })),
        ["back", thing] => Ok(Request::Back(name(thing)?)),
        ["list"] => Ok(Request::List),
        _ => Err(AppError::Usage),
    }
}
```

`run` stays small for now and begins with an empty list each time. `main` prints the answer or the error:

```rust
fn run(args: &[&str]) -> Result<Vec<String>, AppError> {
    let mut loans = Vec::new();
    apply(&mut loans, parse(args)?)
}
```

```rust
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
```

Next the rules, one at a time. Take this one: *a thing that is out cannot be lent again*. Write its test first. The test of the skeleton
goes; it comes back in step 4.

```rust
#[cfg(test)]
mod tests {
    use super::{AppError, Loan, Request, apply};

    fn loan(thing: &str, to: &str) -> Loan {
        Loan {
            thing: thing.into(),
            to: to.into(),
        }
    }

    #[test]
    fn a_thing_is_lent_once() {
        let mut loans = vec![loan("drill", "Ira")];
        let answer = apply(&mut loans, Request::Lend(loan("drill", "Oleh")));
        assert!(matches!(answer, Err(AppError::AlreadyOut(_, to)) if to == "Ira"));
        assert_eq!(loans, [loan("drill", "Ira")]);
    }
}
```

And here is `apply`. Leave out the part `if let Some(old)` at first, run `cargo test` and see the test fail. Then put it in:

```rust
/// The rules. No file, no terminal: that is why they are easy to test.
fn apply(loans: &mut Vec<Loan>, request: Request) -> Result<Vec<String>, AppError> {
    match request {
        Request::Lend(new) => {
            if let Some(old) = loans.iter().find(|loan| loan.thing == new.thing) {
                return Err(AppError::AlreadyOut(new.thing, old.to.clone()));
            }
            let answer = format!("{} is with {} now", new.thing, new.to);
            loans.push(new);
            Ok(vec![answer])
        }
        Request::Back(thing) => {
            let Some(at) = loans.iter().position(|loan| loan.thing == thing) else {
                return Err(AppError::NotOut(thing));
            };
            let loan = loans.remove(at);
            Ok(vec![format!("{} is back from {}", loan.thing, loan.to)])
        }
        Request::List => Ok(loans
            .iter()
            .map(|loan| format!("{}: {}", loan.thing, loan.to))
            .collect()),
    }
}
```

Why so much trouble? A test that you have never seen red could also be one that checks nothing. The compiler warns that `File` and `Damaged`
are never made and that nobody uses `fs`: they wait for step 4. Commit after every action, not at the end.

### Step 4: robust

The program has to remember things between two runs, and with files come the surprises: the file is not there yet, it is damaged, the disk is
full.

```rust
/// Read the file. No file yet means: nothing is lent.
fn load(path: &str) -> Result<Vec<Loan>, AppError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(AppError::File(path.to_string(), error)),
    };
    serde_json::from_str(&text).map_err(|error| AppError::Damaged(path.to_string(), error))
}
```

Only one of these cases is normal: no file at the first start. All others are errors and are told.

```rust
/// Write a new file next to the old one, then let it take the old one's place.
fn save(path: &str, loans: &[Loan]) -> Result<(), AppError> {
    let failed = |error: io::Error| AppError::File(path.to_string(), error);
    let text = serde_json::to_string_pretty(loans).map_err(|error| failed(error.into()))?;
    let new = Path::new(path).with_added_extension("new");
    fs::write(&new, text).map_err(failed)?;
    fs::rename(&new, path).map_err(failed)
}
```

Why not write into the file directly? If the program is stopped halfway, half a file is left. Here the old one stays whole until the new
one is finished.

```rust
/// One whole use: check the words, read, apply the rules, write.
fn run(args: &[&str]) -> Result<Vec<String>, AppError> {
    let [path, words @ ..] = args else {
        return Err(AppError::Usage);
    };
    let request = parse(words)?;
    let changes = request != Request::List;
    let mut loans = load(path)?;
    let answer = apply(&mut loans, request)?;
    if changes {
        save(path, &loans)?;
    }
    Ok(answer)
}
```

The order counts: if a rule says no, `?` leaves before `save`, and the file stays as it was. `list` only reads: it
makes no file, and it works on a file that you may not write.

Now the test of a whole use comes back. It works with a real file, and each test gets its own:

```rust
// At the top of `mod tests`:
use std::path::PathBuf;
use std::{env, fs, process};

use super::run;

// And below:
/// A file of its own for one test, removed at the end.
struct TestFile(PathBuf);

impl TestFile {
    fn new(name: &str) -> TestFile {
        TestFile(env::temp_dir().join(format!("capstone-{}-{name}.json", process::id())))
    }

    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}

impl Drop for TestFile {
    fn drop(&mut self) {
        // Best effort: leftovers in the temporary folder do not matter.
        let _ = fs::remove_file(&self.0);
    }
}

#[test]
fn a_whole_use_survives_a_restart() {
    let file = TestFile::new("whole");
    assert_eq!(
        run(&[file.path(), "lend", "drill", "Ira"]).unwrap(),
        ["drill is with Ira now"]
    );
    assert_eq!(run(&[file.path(), "list"]).unwrap(), ["drill: Ira"]);
    assert_eq!(
        run(&[file.path(), "back", "drill"]).unwrap(),
        ["drill is back from Ira"]
    );
    assert_eq!(run(&[file.path(), "list"]).unwrap(), Vec::<String>::new());
}
```

### Step 5: finish

Put into the `README.md` how to start the program, and one example with its output. Then the honest test: does it work for somebody who has
only what is in git?

```bash
cargo fmt --check
cargo clippy -- -D warnings
git status --short
git clone . ../lent-fresh
cd ../lent-fresh
cargo test
```

`git status --short` must print nothing. A file that you forgot to commit is missing in the fresh copy, and you notice it now, not in
front of others.

## 4. Break it

**Break your main rule.** Delete the whole `if let Some(old)` part in `apply` and run the tests:

```text
tests::a_thing_is_lent_once --- FAILED
```

Good. Now do the same with every rule of your own project. If all tests stay green, you have a rule that nobody guards.

**Make an error comfortable.** Somebody finds the error for a damaged file annoying and changes the last line of `load`:

```rust
Ok(serde_json::from_str(&text).unwrap_or_default())
```

In your `lent` folder, lend two things:

```bash
cargo run -q -- lent.json lend drill Ira
cargo run -q -- lent.json lend tent Oleh
```

Cut off the end of `lent.json` in your editor and lend one more thing:

```bash
cargo run -q -- lent.json lend saw Ira
```

```text
saw is with Ira now
```

Look into the file: only the saw is in it. Everything else is gone, and the program was friendly about it. **An error that you
swallow does not go away. It comes later and costs more.**

## Short rules

- Write down what it will *not* do.
- First one thin path with a test, then more of it. The program works at the end of every day.
- Raw input is looked at in one place, the rules know neither files nor terminal.
- The test of a rule comes before the rule, and you have seen it red.
- Never write over data that you could not read.

## 5. Your turn

### Warm up

Six small methods in [`code/src/lib.rs`](code/src/lib.rs), the core of a task list: add, complete, list what is open, to JSON, from JSON,
remove.

```bash
cargo test -p capstone -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

### Pick an idea

Best is something that you would use yourself. If nothing comes to mind:

| Idea | Three actions | Leave out at first |
| --- | --- | --- |
| Habits | tick off today, show the week, longest streak | reminders |
| Shared costs | add an expense, who owes whom, settle | currencies |
| Plants | add with an interval, water, which are due today | photos |
| Word trainer | add a pair, ask one, show the hardest | sound |
| Bookings of a room (web service) | book, cancel, free times of a day | accounts |

### Milestones

| # | Milestone | Done when |
| --- | --- | --- |
| 1 | Idea | half a page: for whom, three actions, what it will **not** do |
| 2 | Skeleton | one action works from end to end, with a test, in git |
| 3 | Core | all three actions work, with tests for good and bad input |
| 4 | Robust | every error has a message, the data survives a restart, Clippy is quiet |
| 5 | Finish | README written, a fresh clone builds and passes its tests |

Ask somebody for their opinion after milestones 2 and 3, while changes are still cheap.

### Requirements

1. Types of its own for its subject, not only `String` and numbers.
2. Input from outside (words, a file or HTTP), and it is checked.
3. Expected errors are a `Result` with a clear message. No `unwrap` on data from outside.
4. The rules are separate from input and output.
5. Tests of the rules, and at least one of a whole use.
6. `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` pass.
7. The data is kept between runs, if the idea needs it.
8. A `README.md`: what it does, how to start it, one example with output.
9. No secrets and no data of real people: made-up examples only.

### Show it

Ten minutes: the problem (1), the program live (4), its types and parts (3), one wrong turn and what you learned from it (2). Record a
short run beforehand, in case it does not work live.

| Criterion | Points | All of them if |
| --- | --- | --- |
| It works | 30 | the main actions work in a fresh clone |
| Design | 20 | types of its own, rules apart from input and output |
| Errors and input | 15 | bad input gets a clear message, nothing panics |
| Tests | 20 | the rules and one whole use are covered, and the tests are easy to read |
| README and talk | 15 | they explain what and why |

## 6. Check yourself

Read your code as if it were somebody else's, before others do:

- Can a new person start the program with the README alone?
- Do the names say what things are? Does each function do one thing?
- Does a `clone` or an `unwrap` hide a problem?
- What happens with empty input, with very long input, without the file, on a second run?
- Does a test go red if you break the main rule?
- Is each dependency worth it?
- For a web service: time limits, size limits, a health check, a clean stop (the block "A service for real users").

## 7. Go deeper

- Two copies of the program started at the same moment can overwrite each other's file. If that can happen to you, take a database.
- Do you want others to use it? Then the blocks "Tooling" and "Release without fear" come next.
