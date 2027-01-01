# Intro

> **You need first:** nothing, you can start this block right away.

No earlier lesson, but you need Rust, a linker and the course folder on your computer. If you do not have them yet, do
"Start here" in the [README of the course](https://github.com/evocaslab-i-education/rust-foundations#readme) first.

The whole course grows around one small program, Meterbook. It keeps the readings of household meters (electricity,
water, gas). At the end of the course it is a service that several devices send readings to. At the end of this block
it is a program that takes two readings and says how many units were used.

**New here:** a function, `if`, `match` on the result of reading text as a number, one test, and `Option`.

Check that Rust is there:

```bash
cargo --version
```

## 1. Run it

In the course folder:

```bash
cargo run -p intro -- 1200 1340
```

`cargo` first prints a few lines of its own (what it compiles and what it runs); the last line comes from the program:

```text
used 140
```

`-p intro` says which package to run. Everything after `--` goes to the program, not to `cargo`.

## 2. Predict

Write down what each command will print. Then run it and compare.

```bash
cargo run -p intro -- 1200 1200
cargo run -p intro -- 12.5 20
```

## 3. Build

Now write this program yourself. Create a package **outside the course folder**, so your code never gets mixed up with
course updates:

```bash
cargo new meterbook
cd meterbook
```

`cargo` made `Cargo.toml` (the description of the package) and `src/main.rs` (the code). From here you change
`src/main.rs` and run the program after each step. If you get stuck, compare with the whole program of the step in
[`code/examples`](code/examples).

### Step 1: print the difference

Replace all of `src/main.rs`:

```rust
fn main() {
    let before: u32 = 1200;
    let after: u32 = 1340;
    println!("used {}", after - before);
}
```

```bash
cargo run
```

```text
used 140
```

- `fn main` is where the program starts.
- `let` gives a value a name. You cannot change `before` later, and that is normal: variables in Rust do not change
  unless you ask.
- `u32` is a whole number without a sign: from 0 to about 4 billion. It cannot be negative.
- `println!` prints a line. `{}` marks the place for a value. The `!` says this is a macro, not a function; for now,
  just read it as "print".

### Step 2: give the action a name

We will need the difference again and again, so make it a function and check it with a test.

```rust
fn used(before: u32, after: u32) -> u32 {
    after - before
}

fn main() {
    println!("used {}", used(1200, 1340));
}

#[cfg(test)]
mod tests {
    use super::used;

    #[test]
    fn counts_the_units_between_two_readings() {
        assert_eq!(used(1200, 1340), 140);
    }
}
```

```bash
cargo run
cargo test
```

Near the end of the test output:

```text
running 1 test
test tests::counts_the_units_between_two_readings ... ok
```

- In `fn used(before: u32, after: u32) -> u32` the types are always written: what the function takes and what it gives.
- The last line of a function **without a semicolon** is its result. No `return` is needed.
- `#[test]` marks a test, and `assert_eq!` demands that two values are equal. The `#[cfg(test)]` block is compiled
  for tests only; `use super::used;` brings the function of the file into it.

### Step 3: take the numbers from the command line

```rust
use std::env;

fn used(before: u32, after: u32) -> u32 {
    after - before
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("give two readings, for example: 1200 1340");
        return;
    }
    match (args[0].parse::<u32>(), args[1].parse::<u32>()) {
        (Ok(before), Ok(after)) => println!("used {}", used(before, after)),
        _ => eprintln!("a reading is a whole number, 0 or more"),
    }
}
```

Keep the tests of step 2 at the end of the file.

```bash
cargo run -- 1200 1340
cargo run -- 1200
cargo run -- 12.5 20
```

```text
used 140
give two readings, for example: 1200 1340
a reading is a whole number, 0 or more
```

Two lines here are **a recipe for now**: use them, the explanation comes later.

- `env::args().skip(1).collect()` gathers the words of the command line into a list, `Vec<String>`; the first word,
  the name of the program, is skipped. The next block covers lists.
- `args[0].parse::<u32>()` tries to read the first word as a `u32` number.

The rest you can understand now:

- `if` checks a condition. `args.len()` says how many words the list has, and `return` ends `main` early.
- `eprintln!` prints to the error stream: it looks the same on screen, but does not mix with the useful output.
- Reading text can fail, so `parse` does not return a number but a `Result`: `Ok(number)` or `Err(reason)`. `match`
  goes through the cases. `(Ok(before), Ok(after))` fits when both worked, and names the numbers at once. `_` means
  "every other case".

`match` must cover **every** case. Delete the `_` line and the program does not compile:

```text
error[E0004]: non-exhaustive patterns: `(Err(_), _)` not covered
```

The compiler names a case you forgot. Put the line back.

> A coffee machine will not hand out "minus five cents" in change: either there is enough money and a change amount
> exists, or there is not. Option works the same way: when no difference makes sense, the function honestly returns
> None instead of a nonsense number, and match handles each case explicitly. Where the picture breaks: a real machine
> can swallow a coin without a word, while the Rust compiler refuses to build the program if even one case is missing
> from match.

## 4. Break it

Swap the readings:

```bash
cargo run -- 1340 1200
```

```text
thread 'main' (953227) panicked at src/main.rs:4:5:
attempt to subtract with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Your number in brackets will differ. The program **panicked**: it stopped in the middle of its work. The result of
1200 − 1340 is negative, and a `u32` is never negative. `src/main.rs:4:5` shows the place: line 4, character 5.

That check belongs to the debug build. A release build does not check by default:

```bash
cargo run --release -- 1340 1200
```

```text
used 4294967156
```

That is worse than a panic: the answer is wrong and looks sure of itself.

**The repair.** The honest answer of the function here is "there is no difference to give". For "a value or nothing"
Rust has the type `Option<u32>`: `Some(number)` or `None`.

> Picture a box labelled "number": it holds a number or it is empty, and you have to open it to take the number.
> Where the picture breaks: in life you can mistake an empty box for a full one and not notice, while Rust does not
> let you use an `Option<u32>` as a number until you have handled both cases.

Change the function and the arm that calls it:

```rust
fn used(before: u32, after: u32) -> Option<u32> {
    after.checked_sub(before)
}
```

```rust
        (Ok(before), Ok(after)) => match used(before, after) {
            Some(units) => println!("used {units}"),
            None => eprintln!("the second reading is smaller than the first"),
        },
```

`checked_sub` subtracts and returns `None` when the result does not fit the type. `{units}` inside the text puts the
value of the variable right there.

The test has to change too, because the function now gives an `Option`:

```rust
        assert_eq!(used(1200, 1340), Some(140));
        assert_eq!(used(1340, 1200), None);
```

```bash
cargo run -- 1340 1200
cargo test
```

```text
the second reading is smaller than the first
```

Your program now does what [`code/src/main.rs`](code/src/main.rs) does.

## 5. Your turn

Start with Exercise 1: how much change to give when something costs `price` and you are paid `paid`. When the money is
not enough there is no change: `None`.

1. **Open the file** from the course folder in your editor, or in the simple one your system already has:

   | System | Command |
   | --- | --- |
   | Windows | `notepad blocks\intro\code\src\lib.rs` |
   | macOS | `open -e blocks/intro/code/src/lib.rs` |
   | Ubuntu | `gnome-text-editor blocks/intro/code/src/lib.rs` |

   **You should see:** four functions, the first is `change`.
2. **Write the answer.** In `change` replace `todo!()` with your code and save the file.
3. **Check** this exercise alone, from the course folder:

   ```bash
   cargo test -p intro -- --ignored exercise_1
   ```

   **You should see:** `test exercise_1_change ... ok`. **If it says `not yet implemented`:** the file is not saved, or
   `todo!()` is still there. **If `left` and `right` differ:** they are two answers, yours and the expected one. **If you
   see `error`:** the compiler names the line and the reason; start with the first error.

Three more exercises follow. The second task takes and gives text. `&str` is a borrowed text (its arguments), `String` is
a text of your own: `"hello".to_string()` makes one, and `format!("total {sum}")` builds one with a value inside.

The third is the time between two moments, the fourth two purchases from one budget. Replace the other `todo!()` in
[`code/src/lib.rs`](code/src/lib.rs) and check all four from the course folder:

```bash
cargo test -p intro -- --ignored
```

Until a task is solved its test fails with `not yet implemented`. Stuck? There are [hints](hints.en.md); open one at
a time.

## 6. Check yourself

Answer in your own words, then compare: [self-check](self-check.en.md).

## 7. Go deeper

Nothing extra here yet. Go on to the Basics block.
