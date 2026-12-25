# Ecosystem

> **You need first:** [Error handling](../errors/en.md), [Traits and types](../traits/en.md).

The language is small on purpose. Much of everyday work comes from the standard library and from crates on
[crates.io](https://crates.io). This block visits the tools most programs need: macros, collections, data formats,
dates, parsing, randomness and hashing, logging, command lines and configuration. The examples are in
[`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p ecosystem
cargo run -p ecosystem -- greet Ada --times 2
cargo test -p ecosystem
```

## Choosing a crate

A dependency is code you now maintain. Before you add one, look at how recently it was released, who uses it, how
many dependencies it brings (`cargo tree`), its license, and its documentation on [docs.rs](https://docs.rs).

`cargo add serde --features derive` writes the dependency into `Cargo.toml`. Cargo features switch optional parts
on. `default-features = false` turns off what the crate enables by default, so you compile only what you use.
Commit `Cargo.lock` for programs: it records the exact versions, so another machine builds the same thing.

## `macro_rules!`

A macro matches tokens and produces code before type checking. That is why it can take any number of arguments,
which a function cannot.

```rust
macro_rules! max_of {
    ($only:expr) => { $only };
    ($first:expr, $($rest:expr),+ $(,)?) => {{
        let first = $first;
        let rest = max_of!($($rest),+);
        if first > rest { first } else { rest }
    }};
}
```

- `$name:expr` captures an expression; other kinds are `ident`, `ty`, `pat`, `tt`.
- `$(...),+` repeats one or more times, `*` means zero or more.
- Bind an argument with `let` before using it twice: a macro copies the expression, so `$x` written twice runs
  twice.

Write a function or a generic first. A macro is for what they cannot express.

## Collections

| Type | Use it for |
| --- | --- |
| `Vec<T>` | a list in order; the default choice |
| `VecDeque<T>` | a queue, adding and removing at both ends |
| `HashMap<K, V>`, `HashSet<T>` | fast lookup by key; iteration order is not defined |
| `BTreeMap<K, V>`, `BTreeSet<T>` | keys kept sorted |

The `entry` API looks a key up once and lets you insert or update it:

```rust
*counts.entry(letter).or_insert(0) += 1;
```

Pitfall: do not rely on the order of a `HashMap`. It differs between runs. Use a `BTreeMap` or sort.

## Data with serde

`serde` describes how a type maps to data; a format crate (`serde_json`, `toml`) does the reading and writing.

```rust
#[derive(Serialize, Deserialize)]
struct Task {
    title: String,
    #[serde(default)]
    priority: Priority,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}
```

- `default` fills a missing field. `rename_all = "lowercase"` changes the spelling in the data.
- Unknown keys are ignored by default. For configuration files add `#[serde(deny_unknown_fields)]`, so that a typo
  is an error instead of a silently ignored setting.
- Deserialize at the edge of the program into your own types, then work with those.

## Dates and time

Use `std::time::Instant` to measure how long something took: it never goes backwards. `SystemTime` is the wall
clock, which may jump when the machine adjusts it.

For calendars use a library. This block uses [jiff](https://docs.rs/jiff):

```rust
let start: jiff::civil::Date = "2024-02-28".parse()?;
let next = start.checked_add(jiff::Span::new().try_days(1)?)?; // 2024-02-29
```

A `Date` is a calendar day without a time zone. A `Timestamp` is one instant on the time line. A `Zoned` is an
instant seen in a time zone. Store instants in UTC and convert to a time zone when you show them. This repo turns
jiff's default features off, so no time zone database is compiled in; add it if you need time zones.

## Parsing

`str` covers a lot: `split_whitespace`, `split_once`, `lines`, `trim`, `strip_prefix`, and `parse::<T>()` for every
type that implements `FromStr`.

```rust
fn parse_point(text: &str) -> Option<(i32, i32)> {
    let (x, y) = text.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}
```

`?` leaves the function at the first failure. Never `unwrap` on input from outside: bad input is normal, not a bug.
Use `checked_mul` and `checked_add` for numbers that come from input. For grammars beyond a few splits look at a
parser library such as `nom` or `winnow`.

## Randomness and hashing

`rand::rng()` gives a generator for this thread, seeded by the operating system.

```rust
use rand::RngExt;
let die = rand::rng().random_range(1..=6);
```

`StdRng::seed_from_u64(7)` gives the same sequence for the same seed: good for tests and games that replay, wrong
for anything secret. `rand` does not promise the same sequence in a later version.

A cryptographic hash such as SHA-256 (the `sha2` crate) turns data into a fixed-size fingerprint: change one byte
and it changes completely. It does **not** keep a secret and it is **not** enough for passwords: it is fast, so an
attacker can try billions of guesses. Use a slow, salted password hash such as Argon2 (the `argon2` crate). To
prove that a message came from someone with a shared key, use HMAC (the `hmac` crate). Do not write your own
cryptography.

## Logging and tracing

`println!` cannot be filtered or searched. The [`tracing`](https://docs.rs/tracing) crate records events with a
level (`error`, `warn`, `info`, `debug`, `trace`) and named fields:

```rust
tracing::info!(order_id = 7, "order received");
```

Code only emits events. The program decides where they go by installing one subscriber at start, for example
`tracing_subscriber::fmt().init()`. A library must not install one. With the `env-filter` feature of
`tracing-subscriber` the level can come from the `RUST_LOG` variable. A span (`tracing::info_span!`) groups the
events of one piece of work, such as one request. Never log passwords, tokens or personal data.

## Command lines and configuration

[`clap`](https://docs.rs/clap) builds a command line from types. Doc comments become the `--help` text, and wrong
input gets a clear message.

```rust
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Greet a person.
    Greet { name: String, #[arg(long, default_value_t = 1)] times: u8 },
}
```

`Cli::parse()` reads the real arguments; `Cli::try_parse_from([...])` takes a list, which tests use.

Settings usually come in layers, the later one winning: defaults in code, then a file (often TOML), then
environment variables, then command line flags. Load them once at start, check them, and stop with a clear message
if they are wrong. Secrets do not belong in a file that is committed to git.

> When setting up a kitchen, you do not wind copper wire to build your own toaster: you pick a well-maintained
> appliance with a clear manual and check how much counter space it takes — the same way you choose a crate on
> crates.io and inspect `cargo tree`. Layered configuration works like a room thermostat: a factory default of 20 °C,
> your saved schedule of 21 °C, and a manual turn of the dial overriding both. Where the picture breaks: an unused
> gadget just sits in a cupboard, while every crate you add is code that runs during build or execution and becomes
> yours to maintain.

## Exercises

Solve the seven functions in [`code/src/lib.rs`](code/src/lib.rs): word counts, a duration parser, JSON filtering,
date arithmetic, layered configuration, a SHA-256 text and a random draw. Then run:

```bash
cargo test -p ecosystem -- --ignored
```
