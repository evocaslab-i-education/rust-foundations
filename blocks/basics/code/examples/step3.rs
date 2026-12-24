//! Basics, step 3: the readings come from a file.

use std::env;
use std::fs;

struct Reading {
    day: String,
    value: u32,
}

fn parse_line(line: &str) -> Option<Reading> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }
    match parts[1].parse::<u32>() {
        Ok(value) => Some(Reading {
            day: parts[0].to_string(),
            value,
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
        match next.value.checked_sub(previous.value) {
            Some(units) => println!("{} .. {}: used {units}", previous.day, next.day),
            None => println!("{} .. {}: the reading went down", previous.day, next.day),
        }
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Some(units) = pair[1].value.checked_sub(pair[0].value) {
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
    use super::{highest, parse_text};

    #[test]
    fn reads_lines_and_skips_bad_ones() {
        let readings = parse_text("2026-01-31 1200\nnoise\n2026-02-28 1340\n");
        assert_eq!(readings.len(), 2);
        assert_eq!(highest(&readings), Some(("2026-02-28".to_string(), 140)));
    }
}
