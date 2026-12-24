//! Meterbook: a report from a file of readings.
//!
//! Run it with `cargo run -p basics -- blocks/basics/code/data/readings.txt`.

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

fn use_between(previous: &Reading, next: &Reading) -> Use {
    match next.kind {
        Kind::NewMeter => Use::NewMeter,
        Kind::Ordinary => match next.value.checked_sub(previous.value) {
            Some(units) => Use::Units(units),
            None => Use::WentDown,
        },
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

fn parse_text(text: &str) -> Vec<Reading> {
    let mut readings = Vec::new();
    for line in text.lines() {
        match parse_line(line) {
            Some(reading) => readings.push(reading),
            None => eprintln!("skipped: {line}"),
        }
    }
    readings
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

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.clone(), units));
            }
        }
    }
    best
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 1 {
        eprintln!("give the file with the readings");
        return;
    }
    match fs::read_to_string(&args[0]) {
        Ok(text) => report(&parse_text(&text)),
        Err(error) => eprintln!("cannot read {}: {error}", args[0]),
    }
}

#[cfg(test)]
mod tests {
    use super::{Use, highest, parse_line, parse_text, use_between};

    fn use_of(first: &str, second: &str) -> Option<Use> {
        Some(use_between(&parse_line(first)?, &parse_line(second)?))
    }

    #[test]
    fn a_period_is_units_a_new_meter_or_a_drop() {
        assert_eq!(use_of("a 100", "b 140"), Some(Use::Units(40)));
        assert_eq!(use_of("a 100", "b 5 new"), Some(Use::NewMeter));
        assert_eq!(use_of("a 100", "b 90"), Some(Use::WentDown));
    }

    #[test]
    fn a_line_is_a_day_a_value_and_maybe_new() {
        assert!(parse_line("a 100").is_some());
        assert!(parse_line("a 100 new").is_some());
        assert!(parse_line("a 100 old").is_none());
        assert!(parse_line("a ten").is_none());
        assert!(parse_line("a").is_none());
        assert!(parse_line("").is_none());
    }

    #[test]
    fn the_highest_period_ignores_the_new_meter() {
        let readings = parse_text("a 100\nb 140\nc 900 new\nd 950\n");
        assert_eq!(highest(&readings), Some(("d".to_string(), 50)));
        assert_eq!(highest(&[]), None);
    }
}
