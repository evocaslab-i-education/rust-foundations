# Idioms, deeper

> **You need first:** [Idioms and type safety](../idioms/en.md).

Until now you were the only one to call your functions. Now others will: a colleague, or a program that you have never
seen. They do not read your comments. What they must not do has to be impossible, and what they need has to be easy to
find.

**In short:** put the order of the steps into the types, hide optional settings behind a builder, and promise others as
little as you can.

**New here:** a state as a type parameter (**typestate**), the **builder**, `mem::take`, `impl Trait` in parameters and
results, `#[non_exhaustive]`, sealed traits.

## 1. Run it

A small program takes over readings from elsewhere, checks them and prints them in pages of two lines:

```bash
cargo run -p idioms-deep
```

```text
Hall, page 1
2026-05-08   12 kWh
2026-05-15   19 kWh
Hall, page 2
2026-05-22    8 kWh
```

## 2. Predict

In `main` there are four rows, but only three lines are printed. Read `main` in
[`code/src/main.rs`](code/src/main.rs) and answer before you try:

1. What happens if you call `import.uses()` without `check()` before it: a panic, a wrong number, or something else?
2. What does the program print when the value of the third row is 111?

<details>
<summary>The answers</summary>

1. Something else: the program does not compile. An unchecked import has no method `uses`.
2. `the value of 2026-05-15 is smaller than the one before`

</details>

## 3. Build

Write the program in a new package: `cargo new pages`.

### Step 1: a state that the compiler knows

The rows come from another program, so somebody has to check them before they are used. An `enum` could keep the state,
but then `uses` would have to ask every time. Here the state becomes a part of the **type**:

```rust
use std::marker::PhantomData;

/// Nobody has looked at the rows yet.
struct Raw;
/// No value is smaller than the one before it.
struct Checked;

/// Rows from another program. The state is a part of the type.
struct Import<State> {
    rows: Vec<(String, u32)>,
    state: PhantomData<State>,
}

impl Import<Raw> {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            state: PhantomData,
        }
    }

    fn row(mut self, day: impl Into<String>, value: u32) -> Self {
        self.rows.push((day.into(), value));
        self
    }

    /// The only way to a checked import. On an error the day of the bad row comes back.
    fn check(self) -> Result<Import<Checked>, String> {
        for pair in self.rows.windows(2) {
            if pair[1].1 < pair[0].1 {
                return Err(pair[1].0.clone());
            }
        }
        Ok(Import {
            rows: self.rows,
            state: PhantomData,
        })
    }
}
```

- `Import<Raw>` and `Import<Checked>` are two different types. Each has its own `impl` and therefore its own methods.
- `PhantomData<State>` is a field without any size. It is there because Rust wants every type parameter to be used.
- `check` takes `self`, not `&self`. After it the unchecked import is gone, and nobody can add a row to it.

This is called **typestate**. Take it for a few fixed steps in a fixed order. If the state only becomes known while the
program runs, such as "paid" or "cancelled" read from a file, an `enum` is right.

> At the airport you get a boarding pass at the desk, and only with it do they let you to the gate. Nobody at the gate
> weighs your suitcase again. Where the picture breaks: the guard at the gate looks at every pass. The compiler looks
> once, while building, and in the finished program there is no guard and no pass left.

### Step 2: `impl Trait` as a result

What can be done with a checked import?

```rust
impl Import<Checked> {
    /// The units of each period. The subtraction cannot fail: the rows are checked.
    fn uses(&self) -> impl Iterator<Item = (&str, u32)> {
        self.rows
            .windows(2)
            .map(|pair| (pair[1].0.as_str(), pair[1].1 - pair[0].1))
    }
}
```

The real type of this result is long and contains a closure that has no name. `impl Iterator<...>` says: "one certain
type, you only need to know that it is an iterator". No `Vec` is built, and you may change the inside later without
anybody noticing.

In a **parameter** `impl Trait` means the opposite: here the caller chooses the type. That is why `row` takes both `"a"`
and a `String`. The rule of thumb: **accept much, return something definite.**

### Step 3: a builder for the settings

A title, a width, a sign: three settings, and most callers want to change only one. `Style::new("Hall", 5, "kWh")` does not
tell what the 5 is. A builder does:

```rust
/// How the lines look.
#[derive(Debug, PartialEq)]
struct Style {
    title: String,
    width: usize,
    sign: String,
}

/// Collects the settings of a [`Style`]. What nobody sets gets a default.
#[derive(Default)]
#[must_use = "a builder does nothing before `build`"]
struct StyleBuilder {
    title: Option<String>,
    width: Option<usize>,
    sign: Option<String>,
}

impl StyleBuilder {
    fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    fn width(mut self, width: usize) -> Self {
        self.width = Some(width);
        self
    }

    fn sign(mut self, sign: impl Into<String>) -> Self {
        self.sign = Some(sign.into());
        self
    }

    /// `None` when a line would have no room.
    fn build(self) -> Option<Style> {
        let width = self.width.unwrap_or(8);
        if width == 0 {
            return None;
        }
        Some(Style {
            title: self.title.unwrap_or_else(|| "Import".to_string()),
            width,
            sign: self.sign.unwrap_or_else(|| "units".to_string()),
        })
    }
}
```

Every method takes the builder and gives it back, so the calls make a chain. `Option` remembers whether somebody has set
the value. `build` is the edge: here everything is checked once. If all fields are required anyway, leave the builder out
and write the struct with its field names.

### Step 4: take a value out of `&mut self`

The pager collects lines. When a page is full, it hands it out and begins an empty one:

```rust
use std::mem;

/// Collects lines and hands them out as full pages.
struct Pager {
    size: usize,
    lines: Vec<String>,
}

impl Pager {
    /// The page, if this line filled it.
    fn add(&mut self, line: String) -> Option<Vec<String>> {
        self.lines.push(line);
        (self.lines.len() >= self.size).then(|| mem::take(&mut self.lines))
    }

    /// All full pages of `lines`, and the last one even if it is not full.
    fn pages(mut self, lines: impl IntoIterator<Item = String>) -> Vec<Vec<String>> {
        let mut pages = Vec::new();
        for line in lines {
            pages.extend(self.add(line));
        }
        if !self.lines.is_empty() {
            pages.push(self.lines);
        }
        pages
    }
}
```

`add` has only borrowed the pager. If it moved `lines` out, a hole would stay behind, and the compiler does not allow
that. `mem::take` moves the value out and puts an empty one in its place. Nothing is cloned.

| You want to leave behind | Use |
| --- | --- |
| the empty value (`Default`) | `mem::take(&mut self.lines)` |
| a value that you give | `mem::replace(&mut self.name, new_name)` |
| `None` in an `Option` | `self.slot.take()` |

It also works for the whole value: `mem::replace(self, ...)` is the usual way to turn one variant of an `enum` into
another and keep its data.

`main` puts the parts together; copy it from [`code/src/main.rs`](code/src/main.rs), and for now write `.sign("kWh")`.

## 4. Break it

One at a time, and undo each:

| Change | The compiler says |
| --- | --- |
| delete the `match` with `import.check()` | E0599, ``no method named `uses` found for struct `Import<Raw>` `` |
| call `import.row("x", 1);` after the `match` with `import.check()` | E0599, ``no method named `row` found for struct `Import<Checked>` `` |
| in `add`, write `self.lines` instead of `mem::take(&mut self.lines)` | E0507, ``cannot move out of `self.lines` `` |
| a line `StyleBuilder::default().width(3);` on its own | warning: ``unused `StyleBuilder` that must be used`` |

In the second one, `let import = ...` shadows the old variable with `Import<Checked>`; if you give the checked one
another name, `import.row("x", 1)` still fails with E0382 (``use of moved value: `import` ``). For the third one the
compiler suggests `clone`. That would compile, but the old lines would stay in the pager, and every page would repeat
them.

## 5. When others build on your library

Whatever is `pub` in a library is a promise: change it, and other people's programs stop compiling. Two tools keep the
promise small. Both are in [`code/src/utility.rs`](code/src/utility.rs), which belongs to the library; `main.rs` is another
crate and uses it from outside.

```rust
/// What comes through the pipe or the wire. More kinds may follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Utility {
    Electricity,
    Water,
    Gas,
}
```

`#[non_exhaustive]` says: "there may be more one day". Other crates must then have a `_` arm in every `match`, although
all three variants are named (without it: E0004, ``pattern `_` not covered``). So you can add `Heat` without breaking
anybody. In your own crate nothing changes, and there you still want the compiler to show every forgotten place.

```rust
mod private {
    pub trait Sealed {}
}

/// A model of a meter. Others may use this trait, but not implement it.
pub trait Model: private::Sealed {
    fn utility(&self) -> Utility;
}
```

Whoever implements `Model` must also implement `Sealed`, and nobody outside can reach that one: the module `private` is
not `pub`. An attempt ends in E0277. This is a **sealed trait**. Because you know every implementation, you can add a
method to it later.

## Short rules

- A few steps in a fixed order: typestate. A state known only at run time: an enum.
- Many optional settings: a builder with `#[must_use]`. Only required fields: a plain struct.
- Before you write `clone` because of `&mut self`, try `mem::take`.
- Accept `impl Into<String>` or `impl IntoIterator` where callers really have different things. Everywhere else a plain
  type is easier to read, and its errors are shorter.
- Two branches that return different iterators do not fit into one `impl Iterator` (E0308). Take
  `Box<dyn Iterator<Item = ...>>`.
- None of these patterns is free. In a program that only you use, you often need none.

## 6. Your turn

Six tasks in [`code/src/lib.rs`](code/src/lib.rs): a post that can be published only once, a request with a builder, a
buffer, a job with steps, and a function that accepts many kinds of lists.

```bash
cargo test -p idioms-deep -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.

## 7. Check yourself

[Self-check](self-check.en.md).
