//! Examples of the ecosystem block: run them with `cargo run -p ecosystem`.
//!
//! Try the command line too: `cargo run -p ecosystem -- greet Ada --times 2`.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use clap::{Parser, Subcommand};
use jiff::{Span, civil::Date};
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{RngExt, SeedableRng};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The largest of the arguments: one rule for one value, one for a list (repetition).
macro_rules! max_of {
    ($only:expr) => {
        $only
    };
    ($first:expr, $($rest:expr),+ $(,)?) => {{
        let first = $first;
        let rest = max_of!($($rest),+);
        if first > rest { first } else { rest }
    }};
}

/// Count how often each letter occurs; `entry` looks the key up only once.
fn letter_counts(word: &str) -> HashMap<char, u32> {
    let mut counts = HashMap::new();
    for letter in word.chars() {
        *counts.entry(letter).or_insert(0) += 1;
    }
    counts
}

/// A `VecDeque` is a queue: push at the back, pop at the front.
fn serve_in_order(names: &[&str]) -> Vec<String> {
    let mut queue: VecDeque<&str> = names.iter().copied().collect();
    let mut served = Vec::new();
    while let Some(name) = queue.pop_front() {
        served.push(name.to_owned());
    }
    served
}

/// A `BTreeSet` keeps its values unique and sorted.
fn unique_sorted(values: &[u32]) -> Vec<u32> {
    values
        .iter()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The importance of a task, written in lower case in JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Priority {
    #[default]
    Normal,
    High,
}

/// A task as it is stored in JSON.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Task {
    title: String,
    #[serde(default)]
    priority: Priority,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

/// The date `days` after `start`; calendar arithmetic belongs to a date library.
fn days_later(start: Date, days: i64) -> Result<Date, jiff::Error> {
    start.checked_add(Span::new().try_days(days)?)
}

/// Parse "x,y" into two numbers; every step can fail and says so with `Option`.
fn parse_point(text: &str) -> Option<(i32, i32)> {
    let (x, y) = text.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// The same seed gives the same shuffle: good for tests, useless for secrets.
fn shuffled(seed: u64) -> Vec<u32> {
    // omma:ignore rust-predictable-rng the lesson shows a replayable shuffle, not a secret
    let mut rng = StdRng::seed_from_u64(seed);
    let mut cards: Vec<u32> = (1..=10).collect();
    cards.shuffle(&mut rng);
    cards
}

/// SHA-256 of the data as hexadecimal text.
fn fingerprint(data: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    for byte in Sha256::digest(data) {
        // Writing into a String cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// A writer that keeps what the logger wrote, so that a test can read it.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Log one event with fields and return the log text. A real program installs its subscriber once.
fn logged_order(id: u32) -> String {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .without_time()
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(order_id = id, "order received");
        tracing::debug!("hidden: below the chosen level");
    });
    let bytes = captured.0.lock().unwrap_or_else(PoisonError::into_inner);
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The command line of this example program.
#[derive(Debug, Parser)]
#[command(name = "ecosystem", about = "Examples of the ecosystem block")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Greet a person.
    Greet {
        name: String,
        #[arg(long, default_value_t = 1)]
        times: u8,
    },
}

/// Settings read from a TOML file; missing keys take the default.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
struct Settings {
    greeting: String,
    retries: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            greeting: String::from("Hello"),
            retries: 3,
        }
    }
}

/// The lines that `greet` prints.
fn greetings(settings: &Settings, name: &str, times: u8) -> Vec<String> {
    (0..times)
        .map(|_| format!("{}, {name}!", settings.greeting))
        .collect()
}

fn tour() -> Result<(), Box<dyn std::error::Error>> {
    println!("max_of!: {}", max_of!(3, 9, 4));
    let counts: BTreeMap<_, _> = letter_counts("banana").into_iter().collect();
    println!("letters: {counts:?}");
    println!("queue: {:?}", serve_in_order(&["Ada", "Alan"]));
    println!("unique: {:?}", unique_sorted(&[3, 1, 3, 2]));

    let task = Task {
        title: String::from("read"),
        priority: Priority::High,
        note: None,
    };
    println!("json: {}", serde_json::to_string(&task)?);

    let start: Date = "2024-02-28".parse()?;
    println!("next day: {}", days_later(start, 1)?);
    println!("point: {:?}", parse_point(" 3, -4 "));
    println!("shuffled: {:?}", shuffled(7));
    println!("a random die: {}", rand::rng().random_range(1..=6));
    println!("sha256(\"abc\"): {}", fingerprint(b"abc"));
    print!("log: {}", logged_order(7));
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse().command {
        None => tour()?,
        Some(Command::Greet { name, times }) => {
            let settings: Settings = toml::from_str("greeting = \"Hi\"")?;
            println!("retries: {}", settings.retries);
            for line in greetings(&settings, &name, times) {
                println!("{line}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        Cli, Command, Priority, Settings, Task, days_later, fingerprint, greetings, letter_counts,
        logged_order, parse_point, serve_in_order, shuffled, unique_sorted,
    };
    use clap::Parser;
    use jiff::civil::date;

    #[test]
    fn macro_picks_the_largest() {
        assert_eq!(max_of!(5), 5);
        assert_eq!(max_of!(3, 9, 4,), 9);
    }

    #[test]
    fn collections_do_their_jobs() {
        assert_eq!(letter_counts("banana").get(&'a'), Some(&3));
        assert_eq!(serve_in_order(&["a", "b"]), ["a", "b"]);
        assert_eq!(unique_sorted(&[3, 1, 3]), [1, 3]);
    }

    #[test]
    fn json_round_trip_uses_the_attributes() {
        let task: Task = serde_json::from_str(r#"{"title":"x","priority":"high"}"#).unwrap();
        assert_eq!(task.priority, Priority::High);
        assert_eq!(
            serde_json::to_string(&task).unwrap(),
            r#"{"title":"x","priority":"high"}"#
        );
    }

    #[test]
    fn dates_know_leap_years() {
        assert_eq!(days_later(date(2024, 2, 28), 1).unwrap(), date(2024, 2, 29));
        assert_eq!(days_later(date(2025, 2, 28), 1).unwrap(), date(2025, 3, 1));
        assert!("2025-02-29".parse::<jiff::civil::Date>().is_err());
    }

    #[test]
    fn points_parse_or_not() {
        assert_eq!(parse_point("1,2"), Some((1, 2)));
        assert_eq!(parse_point("1;2"), None);
        assert_eq!(parse_point("a,2"), None);
    }

    #[test]
    fn a_seed_repeats_the_shuffle() {
        assert_eq!(shuffled(1), shuffled(1));
        let mut sorted = shuffled(1);
        sorted.sort_unstable();
        assert_eq!(sorted, (1..=10).collect::<Vec<_>>());
    }

    #[test]
    fn sha256_of_abc_is_the_published_value() {
        assert_eq!(
            fingerprint(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn the_log_has_the_field_and_skips_debug() {
        let log = logged_order(42);
        assert!(log.contains("order_id=42"), "{log}");
        assert!(!log.contains("hidden"), "{log}");
    }

    #[test]
    fn the_command_line_is_parsed() {
        let cli = Cli::try_parse_from(["ecosystem", "greet", "Ada", "--times", "2"]).unwrap();
        let Some(Command::Greet { name, times }) = cli.command else {
            panic!("expected greet");
        };
        assert_eq!(
            greetings(&Settings::default(), &name, times),
            ["Hello, Ada!", "Hello, Ada!"]
        );
        assert!(Cli::try_parse_from(["ecosystem", "greet"]).is_err());
    }

    #[test]
    fn settings_fill_in_defaults_and_reject_unknown_keys() {
        let settings: Settings = toml::from_str("retries = 5").unwrap();
        assert_eq!(settings.greeting, "Hello");
        assert_eq!(settings.retries, 5);
        assert!(toml::from_str::<Settings>("retrys = 5").is_err());
    }
}
