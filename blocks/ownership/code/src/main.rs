//! Meterbook: `add` puts a reading into the file, and the report shows it.
//!
//! Run it with `cargo run -p ownership -- <file> [add <day> <value> [new]]`.

use std::env;
use std::fs;

enum Kind {
    Ordinary,
    NewMeter,
}

struct Reading {
    day: String,
    value: u32,
    kind: Kind,
}

/// What the difference between two neighbouring readings means.
#[derive(Debug, PartialEq)]
enum Use {
    Units(u32),
    NewMeter,
    WentDown,
}

#[derive(Debug, PartialEq)]
enum Added {
    Yes,
    WentDown,
}

fn use_between(previous: &Reading, next: &Reading) -> Use {
    match next.kind {
        Kind::NewMeter => Use::NewMeter,
        Kind::Ordinary => match next.value.checked_sub(previous.value) {
            Some(units) => Use::Units(units),
            None => Use::WentDown,
        },
    }
}

/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Added {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => Added::WentDown,
        _ => {
            readings.push(reading);
            Added::Yes
        }
    }
}

fn parse_line(line: &str) -> Option<Reading> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 && parts[2] == "new" {
        Kind::NewMeter
    } else {
        return None;
    };
    match parts[1].parse::<u32>() {
        Ok(value) => Some(Reading {
            day: parts[0].to_string(),
            value,
            kind,
        }),
        Err(_) => None,
    }
}

/// All readings, or `None` when some line is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Option<Vec<Reading>> {
    let mut readings = Vec::new();
    for line in text.lines() {
        let Some(reading) = parse_line(line) else {
            eprintln!("not a reading: {line}");
            return None;
        };
        readings.push(reading);
    }
    Some(readings)
}

fn to_line(reading: &Reading) -> String {
    match reading.kind {
        Kind::Ordinary => format!("{} {}\n", reading.day, reading.value),
        Kind::NewMeter => format!("{} {} new\n", reading.day, reading.value),
    }
}

fn to_text(readings: &[Reading]) -> String {
    let mut text = String::new();
    for reading in readings {
        text.push_str(&to_line(reading));
    }
    text
}

fn report(readings: &[Reading]) {
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        let text = match use_between(previous, next) {
            Use::Units(units) => format!("used {units}"),
            Use::NewMeter => "new meter".to_string(),
            Use::WentDown => "the reading went down".to_string(),
        };
        println!("{} .. {}: {text}", previous.day, next.day);
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

/// The day that ends the period with the most units, borrowed from `readings`.
fn highest(readings: &[Reading]) -> Option<(&str, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.as_str(), units));
            }
        }
    }
    best
}

fn load(path: &str) -> Option<Vec<Reading>> {
    match fs::read_to_string(path) {
        Ok(text) => parse_text(&text),
        Err(error) => {
            eprintln!("cannot read {path}: {error}");
            None
        }
    }
}

/// Add the reading that `words` describe and save the file. `false` when nothing was saved.
fn add_and_save(path: &str, readings: &mut Vec<Reading>, words: &[String]) -> bool {
    let Some(reading) = parse_line(&words.join(" ")) else {
        eprintln!("give a day, a value and, after a replacement, the word new");
        return false;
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

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let path = &args[0];
    let Some(mut readings) = load(path) else {
        return;
    };
    if args.len() > 1 && !add_and_save(path, &mut readings, &args[2..]) {
        return;
    }
    report(&readings);
}

#[cfg(test)]
mod tests {
    use super::{Added, add, highest, parse_line, parse_text, to_text};

    #[test]
    fn a_smaller_value_is_not_added() {
        let mut readings = Vec::new();
        for (line, expected) in [
            ("a 100", Added::Yes),
            ("b 90", Added::WentDown),
            ("c 100", Added::Yes),
            ("d 5 new", Added::Yes),
            ("e 4", Added::WentDown),
        ] {
            let added = parse_line(line).map(|reading| add(&mut readings, reading));
            assert_eq!(added, Some(expected), "{line}");
        }
        assert_eq!(readings.len(), 3);
    }

    #[test]
    fn saved_text_reads_back() {
        let text = "a 100\nb 5 new\n";
        let saved = parse_text(text).map(|readings| to_text(&readings));
        assert_eq!(saved.as_deref(), Some(text));
    }

    #[test]
    fn a_bad_line_stops_the_load() {
        assert!(parse_text("a 100\nnoise\n").is_none());
    }

    #[test]
    fn highest_borrows_the_day() {
        let readings = parse_text("a 100\nb 140\n").unwrap_or_default();
        assert_eq!(highest(&readings), Some(("b", 40)));
    }
}
