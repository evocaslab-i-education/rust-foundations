# Tooling

> **You need first:** [Idioms and type safety](../idioms/en.md).

This block is optional. Open it when your program gets its first bigger dependencies, or when others start to use it.
Three questions come up then: how to leave parts out, how to test more than you can think of, and how to notice that a
dependency has become a risk.

**In short:** a **feature** switches a part of a package on. A **property test** invents its own cases and shows the
smallest one that fails. A few commands before each commit look for the rest.

**New here:** `[features]` and `cfg`, `proptest`, `cargo tree`, version numbers, `cargo deny`, workspaces.

## 1. Run it

```bash
cargo run -p tooling
cargo run -p tooling --features bars
```

```text
2026-01: 62
2026-02: 123
2026-03: 131
```

```text
2026-01: 62 ######
2026-02: 123 ############
2026-03: 131 #############
```

The same source, two different programs. In the first one the bars are not switched off: they were never compiled.

## 2. Predict

A price in steps: 20 cents for each of the first 100 units of a period, 60 for the rest. Somebody claims: "It does not
matter how often I read the meter. Two short periods cost as much as one long period with the same units."

Is it true? If not, find the two **smallest** periods that show it. Write them down; in step 2 a program will look for
them.

## 3. Build

### Step 1: a part you can leave out

Make a new package with `cargo new months`. A feature is declared in `Cargo.toml`:

```toml
[features]
bars = []
```

The brackets are for other features that `bars` would switch on; it needs none. In the code,
[`cfg`](code/src/main.rs) decides what gets compiled at all:

```rust
/// One `#` for each full ten units.
#[cfg(feature = "bars")]
fn bar(units: usize) -> String {
    format!(" {}", "#".repeat(units / 10))
}

#[cfg(not(feature = "bars"))]
fn bar(_units: usize) -> String {
    String::new()
}

fn line(month: &str, units: usize) -> String {
    format!("{month}: {units}{}", bar(units))
}

fn main() {
    for (month, units) in [("2026-01", 62), ("2026-02", 123), ("2026-03", 131)] {
        println!("{}", line(month, units));
    }
}
```

There are always two programs now, so check both: `cargo test` and `cargo test --all-features`.

You have used features from the other side already: `cargo add tokio --features macros,net` switched parts of `tokio` on.
A library may also have **default** features, which are on unless you write `default-features = false`.

When two crates in your program use the same library, Cargo builds it **once**, with everything that either of them asked
for. That is why a feature may only **add** something. A feature `no_colour` that takes the colours away would take them
from the other crate too.

### Step 2: a test that invents its cases

Back to your `meterbook`. A crate that only tests need goes into its own list:

```bash
cargo add --dev proptest@1.12.0
```

A new file, `tests/properties.rs`:

```rust
use meterbook::price::{Flat, Money, Price, Steps, Units};
use proptest::prelude::*;

proptest! {
    #[test]
    fn steps_with_one_price_are_flat(cents in 0..1000u64, limit in 0..1000u32, units in 0..5000u32) {
        let steps = Steps { low: Money(cents), limit: Units(limit), high: Money(cents) };
        prop_assert_eq!(steps.cost(Units(units)), Flat { each: Money(cents) }.cost(Units(units)));
    }

    #[test]
    fn two_short_periods_cost_as_much_as_one_long(first in 0..1000u32, second in 0..1000u32) {
        let steps = Steps { low: Money(20), limit: Units(100), high: Money(60) };
        let apart = steps.cost(Units(first)).0 + steps.cost(Units(second)).0;
        prop_assert_eq!(apart, steps.cost(Units(first + second)).0);
    }
}
```

A test like this gives no example. It says a **rule** and from which range the numbers may come. `proptest` tries 256
random cases. Run `cargo test --test properties`:

```text
minimal failing input: first = 1, second = 100
```

101 units: that is your answer from section 2. The first failure was with some random large pair. After it `proptest`
made the numbers smaller and smaller, as long as the test still failed. This is called **shrinking**, and it is why you
can see the reason at once: together one unit lands above the limit, apart none does.

So the program is right, and the claim was wrong: with such a price, reading more often is cheaper. What is true is a
weaker rule:

```rust
prop_assert!(apart <= steps.cost(Units(first + second)).0);
```

Give the test the name `two_short_periods_never_cost_more`, and it passes. `proptest` has also written a file
`properties.proptest-regressions`. Commit it: the case found today is then tried first on every machine.

> This step uses `proptest` 1.12.0. It is not a part of the course's own tests.

### Step 3: look before you commit

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`fmt --check` complains about code that is not formatted (`cargo fmt` repairs it). `clippy` finds typical mistakes, and
`-D warnings` turns each finding into an error. If one is wrong for your case, silence that one and say why:

```rust
#[expect(clippy::too_many_lines, reason = "one long table reads better in one place")]
```

`expect` is better than `allow`: when the finding is gone one day, the compiler tells you to remove the line.

Put the same three commands into the automatic check of your repository. What only runs when somebody remembers it
does not run.

## 4. Break it

In `months`, write the name of the feature wrong above the first `bar`: `#[cfg(feature = "bar")]`. Then
`cargo run --features bars`:

```text
warning: unexpected `cfg` condition value: `bar`
...
error[E0425]: cannot find function `bar` in this scope
...
note: found an item that was configured out
```

The function is right there in the file, and yet it "cannot be found": for the compiler, code behind a `cfg` that is off
does not exist. Read the notes below the error; they name the item. And read the **warning** above it: that one names the
real mistake. Correct the name.

## What your program really contains

```bash
cargo tree
```

```text
meterbook v0.1.0
└── jiff v1.1.1
    └── jiff-core v1.1.1
[dev-dependencies]
└── proptest v1.12.0
```

(The start of the list; `proptest` brings many more.) Each line is foreign code that runs with your rights, on your
computer and on that of your users. Some of it already runs while **building**. So before you add a crate: who maintains
it, what does it bring along, and would twenty lines of your own do?

**Which version?** `jiff = "1.1.1"` does not mean "exactly 1.1.1" but "1.1.1 or newer, as long as nothing breaks". By
agreement, what breaks other people's code changes the first number that is not 0:

| In `Cargo.toml` | Cargo may take | but not |
| --- | --- | --- |
| `"1.2.3"` | `1.2.4`, `1.9.0` | `2.0.0` |
| `"0.2.3"` | `0.2.9` | `0.3.0` |

`Cargo.lock` holds the versions that were really taken. Commit it, and all build the same thing. `cargo update` takes
newer ones; `cargo build --locked` refuses to change the file, which is right for automatic checks.

**Has one of them a known hole?** People collect such reports in a public list, and `cargo deny` compares it with your
`Cargo.lock`. It needs the network:

```bash
cargo install --locked cargo-deny
cargo deny check advisories
```

`advisories ok` holds for today. The list grows while your code stays the same, so let it run once a week as well, not
only when you commit.

> A crate is like an electrician you let into the house: useful, and with a key. You ask who that is **before** you hand
> over the key, and you do not give one to somebody who only has to change a bulb. Where the picture breaks: a crate
> brings along others, whom you never met, and they get the same key.

## Two more tools

- A **workspace** holds several packages in one repository with one `Cargo.lock` and one `target` folder. This course is
  one: `cargo test -p tooling` picks a package, `--workspace` takes all. Make one when the library and two programs over
  it each deserve a `Cargo.toml` of their own.
- `cargo nextest run` (a separate program, `cargo install --locked cargo-nextest`) runs tests faster and shows them more
  clearly. It does not run the examples from comments, so keep `cargo test --doc` next to it.

## 5. Your turn

Four functions in [`code/src/lib.rs`](code/src/lib.rs), each a small piece of what these tools do for you: may Cargo take
this version, which features does it build, what changed in the lock file, and what is the smallest number that fails?

```bash
cargo test -p tooling -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).
