//! Ownership, step 1: `add` puts a reading into the list.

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

fn add(readings: &mut Vec<Reading>, reading: Reading) {
    readings.push(reading);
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
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        eprintln!("usage: <file> [add <day> <value> [new]]");
        return;
    }
    let mut readings = match fs::read_to_string(&args[0]) {
        Ok(text) => parse_text(&text),
        Err(error) => {
            eprintln!("cannot read {}: {error}", args[0]);
            return;
        }
    };
    if args.len() > 1 {
        match parse_line(&args[2..].join(" ")) {
            Some(reading) => add(&mut readings, reading),
            None => eprintln!("give a day, a value and, after a replacement, the word new"),
        }
    }
    report(&readings);
}

#[cfg(test)]
mod tests {
    use super::{add, parse_line};

    #[test]
    fn add_puts_the_reading_at_the_end() {
        let mut readings = Vec::new();
        if let Some(reading) = parse_line("a 100") {
            add(&mut readings, reading);
        }
        assert_eq!(readings.len(), 1);
    }
}
