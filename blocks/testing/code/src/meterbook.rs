//! Meterbook as a library: the rules and the commands. It prints nothing and does not know the time.

pub mod price;

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fs;
use std::io;

use price::{Flat, Money, Price, Steps};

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

/// Put `reading` at the end of the list, unless it is smaller than the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    match readings.last() {
        Some(last) if use_between(last, &reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => {
            readings.push(reading);
            Ok(())
        }
    }
}

/// Why a line is not a reading.
#[derive(Debug, PartialEq)]
pub enum LineError {
    WrongWords,
    NotANumber(String),
    NotNew(String),
}

fn reason(error: &LineError) -> String {
    match error {
        LineError::WrongWords => "expected a day, a value and maybe the word new".to_string(),
        LineError::NotANumber(word) => format!("`{word}` is not a value"),
        LineError::NotNew(word) => format!("`{word}` should be `new`"),
    }
}

/// Everything that can stop the program.
#[derive(Debug)]
pub enum AppError {
    Usage,
    Read(io::Error),
    Line(usize, LineError),
    Input(LineError),
    WentDown(u32),
    Write(io::Error),
    Price(String),
}

/// What to tell the user.
#[must_use]
pub fn describe(error: &AppError) -> String {
    match error {
        AppError::Usage => {
            "usage: <file> [add <day or today> <value> [new] | cost <price>... | months]"
                .to_string()
        }
        AppError::Read(cause) => format!("cannot read the file: {cause}"),
        AppError::Line(number, error) => format!("line {number}: {}", reason(error)),
        AppError::Input(error) => reason(error),
        AppError::WentDown(last) => format!("not added: the last value is already {last}"),
        AppError::Write(cause) => format!("cannot write the file: {cause}"),
        AppError::Price(word) => format!("`{word}` is not a price"),
    }
}

/// 2: what the program was given is wrong. 1: the system failed.
#[must_use]
pub fn exit_code(error: &AppError) -> u8 {
    match error {
        AppError::Usage
        | AppError::Line(..)
        | AppError::Input(_)
        | AppError::WentDown(_)
        | AppError::Price(_) => 2,
        AppError::Read(_) | AppError::Write(_) => 1,
    }
}

fn parse_line(line: &str) -> Result<Reading, LineError> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let kind = if parts.len() == 2 {
        Kind::Ordinary
    } else if parts.len() == 3 {
        if parts[2] != "new" {
            return Err(LineError::NotNew(parts[2].to_string()));
        }
        Kind::NewMeter
    } else {
        return Err(LineError::WrongWords);
    };
    let Ok(value) = parts[1].parse::<u32>() else {
        return Err(LineError::NotANumber(parts[1].to_string()));
    };
    Ok(Reading {
        day: parts[0].to_string(),
        value,
        kind,
    })
}

/// All readings, or the first line that is not a reading: saving must not lose it.
fn parse_text(text: &str) -> Result<Vec<Reading>, AppError> {
    text.lines()
        .enumerate()
        .map(|(index, line)| parse_line(line).map_err(|error| AppError::Line(index + 1, error)))
        .collect()
}

fn to_line(reading: &Reading) -> String {
    match reading.kind {
        Kind::Ordinary => format!("{} {}\n", reading.day, reading.value),
        Kind::NewMeter => format!("{} {} new\n", reading.day, reading.value),
    }
}

fn to_text(readings: &[Reading]) -> String {
    readings.iter().map(to_line).collect()
}

fn report(readings: &[Reading]) -> Vec<String> {
    let mut lines: Vec<String> = readings
        .windows(2)
        .map(|pair| {
            let text = match use_between(&pair[0], &pair[1]) {
                Use::Units(units) => format!("used {units}"),
                Use::NewMeter => "new meter".to_string(),
                Use::WentDown => "the reading went down".to_string(),
            };
            format!("{} .. {}: {text}", pair[0].day, pair[1].day)
        })
        .collect();
    lines.push(match highest(readings) {
        Some((day, units)) => format!("highest: {units} units, up to {day}"),
        None => "nothing to compare yet".to_string(),
    });
    lines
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

fn load(path: &str) -> Result<Vec<Reading>, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Read)?;
    parse_text(&text)
}

fn save(path: &str, readings: &[Reading]) -> Result<(), AppError> {
    fs::write(path, to_text(readings)).map_err(AppError::Write)
}

/// Where the day comes from.
pub trait Clock {
    /// Today, written as `2026-03-31`.
    fn today(&self) -> String;
}

/// Add the reading that `words` describe and save the file. The word `today` stands for the day.
fn add_and_save(
    path: &str,
    readings: &mut Vec<Reading>,
    words: &[String],
    clock: &dyn Clock,
) -> Result<(), AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    let reading = parse_line(&words.join(" ")).map_err(AppError::Input)?;
    add(readings, reading)?;
    save(path, readings)
}

/// Read a whole number of cents, or units, that is a part of the price `word`.
fn parse_number(text: &str, word: &str) -> Result<u32, AppError> {
    text.parse::<u32>()
        .map_err(|_| AppError::Price(word.to_string()))
}

/// `26` is a flat price, `20/100/35` is a price in steps.
fn parse_price(word: &str) -> Result<Box<dyn Price>, AppError> {
    let parts: Vec<&str> = word.split('/').collect();
    if parts.len() == 1 {
        return Ok(Box::new(Flat {
            cents: parse_number(parts[0], word)?,
        }));
    }
    if parts.len() == 3 {
        return Ok(Box::new(Steps {
            low: parse_number(parts[0], word)?,
            limit: parse_number(parts[1], word)?,
            high: parse_number(parts[2], word)?,
        }));
    }
    Err(AppError::Price(word.to_string()))
}

/// The units of each period and the day that ends it. Periods without units are left out.
fn uses(readings: &[Reading]) -> Vec<(&str, u32)> {
    readings
        .windows(2)
        .filter_map(|pair| match use_between(&pair[0], &pair[1]) {
            Use::Units(units) => Some((pair[1].day.as_str(), units)),
            Use::NewMeter | Use::WentDown => None,
        })
        .collect()
}

fn total(readings: &[Reading], price: &dyn Price) -> Money {
    let cents = uses(readings)
        .iter()
        .map(|(_, units)| price.cost(*units).0)
        .sum();
    Money(cents)
}

/// One price: a line for each period. Several prices: the total of each and the cheapest.
fn show_cost(path: &str, words: &[String]) -> Result<Vec<String>, AppError> {
    let readings = load(path)?;
    let mut prices = Vec::new();
    for word in words {
        prices.push(parse_price(word)?);
    }
    if prices.len() == 1 {
        return Ok(cost_lines(&readings, prices[0].as_ref()));
    }
    let mut lines = Vec::new();
    let mut best: Option<(Money, String)> = None;
    for price in &prices {
        let money = total(&readings, price.as_ref());
        lines.push(format!("{}: {money}", price.label()));
        let is_cheaper = match &best {
            Some((least, _)) => money < *least,
            None => true,
        };
        if is_cheaper {
            best = Some((money, price.label()));
        }
    }
    if let Some((_, label)) = best {
        lines.push(format!("cheapest: {label}"));
    }
    Ok(lines)
}

fn cost_lines(readings: &[Reading], price: &dyn Price) -> Vec<String> {
    let mut lines = vec![price.label()];
    for (day, units) in uses(readings) {
        lines.push(format!("{day}: {}", price.line(units)));
    }
    lines.push(format!("total: {}", total(readings, price)));
    lines
}

/// The units of each month, `2026-03`. A period counts for the month in which it ends.
fn by_month(readings: &[Reading]) -> BTreeMap<&str, u32> {
    let mut months = BTreeMap::new();
    for (day, units) in uses(readings) {
        let month = day.get(..7).unwrap_or(day);
        *months.entry(month).or_insert(0) += units;
    }
    months
}

/// A line for each month, then the two months with the most units, the highest first.
fn show_months(path: &str) -> Result<Vec<String>, AppError> {
    let readings = load(path)?;
    let months = by_month(&readings);
    let mut lines: Vec<String> = months
        .iter()
        .map(|(month, units)| format!("{month}: {units}"))
        .collect();
    let mut order: Vec<(&str, u32)> = months.into_iter().collect();
    order.sort_by_key(|(_, units)| Reverse(*units));
    let names: Vec<&str> = order.iter().take(2).map(|(month, _)| *month).collect();
    lines.push(format!("most in: {}", names.join(", ")));
    Ok(lines)
}

/// The lines to print.
///
/// # Errors
///
/// Returns what stopped the program; [`describe`] turns it into a text.
pub fn run(args: &[String], clock: &dyn Clock) -> Result<Vec<String>, AppError> {
    if args.len() > 2 && args[1] == "cost" {
        return show_cost(&args[0], &args[2..]);
    }
    if args.len() == 2 && args[1] == "months" {
        return show_months(&args[0]);
    }
    if args.is_empty() || (args.len() > 1 && args[1] != "add") {
        return Err(AppError::Usage);
    }
    let path = &args[0];
    let mut readings = load(path)?;
    if args.len() > 1 {
        add_and_save(path, &mut readings, &args[2..], clock)?;
    }
    Ok(report(&readings))
}

#[cfg(test)]
mod tests {
    use super::{
        AppError, Money, Use, by_month, describe, exit_code, highest, load, parse_price,
        parse_text, to_text, total, use_between, uses,
    };

    #[test]
    fn a_difference_has_one_of_three_meanings() -> Result<(), AppError> {
        let cases = [
            ("a 10\nb 15\n", Use::Units(5)),
            ("a 10\nb 10\n", Use::Units(0)),
            ("a 10\nb 9\n", Use::WentDown),
            ("a 10\nb 3 new\n", Use::NewMeter),
        ];
        for (text, expected) in cases {
            let readings = parse_text(text)?;
            assert_eq!(
                use_between(&readings[0], &readings[1]),
                expected,
                "text {text:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn the_first_of_equal_periods_is_the_highest() -> Result<(), AppError> {
        let readings = parse_text("a 10\nb 15\nc 20\n")?;
        assert_eq!(highest(&readings), Some(("b", 5)));
        Ok(())
    }

    #[test]
    fn saved_text_reads_back() {
        let saved = parse_text("a 100\nb 5 new\n").map(|readings| to_text(&readings));
        assert_eq!(saved.ok().as_deref(), Some("a 100\nb 5 new\n"));
    }

    #[test]
    fn a_damaged_line_has_a_number_and_exit_code_2() {
        let error = parse_text("a 100\nb 1x\n").err();
        let said = error
            .as_ref()
            .map(|error| (describe(error), exit_code(error)));
        assert_eq!(said, Some(("line 2: `1x` is not a value".to_string(), 2)));
    }

    #[test]
    fn a_missing_file_has_exit_code_1() {
        let code = load("no-such-file.txt")
            .err()
            .map(|error| exit_code(&error));
        assert_eq!(code, Some(1));
        assert_eq!(exit_code(&AppError::WentDown(1)), 2);
    }

    #[test]
    fn prices_of_different_types_are_compared() {
        let costs = |word: &str| {
            let readings = parse_text("a 1200\nb 1340\nc 1490\nd 5 new\ne 65\n").ok()?;
            let price = parse_price(word).ok()?;
            Some(total(&readings, price.as_ref()))
        };
        assert_eq!(costs("26"), Some(Money(9100)));
        assert_eq!(costs("20/100/35"), Some(Money(8350)));
        assert_eq!(costs("20/100/60"), Some(Money(10600)));
    }

    #[test]
    fn a_bad_price_is_named_whole() {
        let said = |word: &str| parse_price(word).err().map(|error| describe(&error));
        assert_eq!(
            said("20/x/35"),
            Some("`20/x/35` is not a price".to_string())
        );
        assert_eq!(said("20/35"), Some("`20/35` is not a price".to_string()));
        assert_eq!(said("26"), None);
    }

    #[test]
    fn uses_leave_out_a_new_meter() {
        let readings = parse_text("a 10\nb 15\nc 2 new\nd 9\n").unwrap_or_default();
        assert_eq!(uses(&readings), [("b", 5), ("d", 7)]);
    }

    #[test]
    fn months_add_up_and_stay_in_order() {
        let text = "2026-02-20 10\n2026-03-01 15\n2026-03-20 40\n2026-04-02 41\n";
        let readings = parse_text(text).unwrap_or_default();
        let months: Vec<(&str, u32)> = by_month(&readings).into_iter().collect();
        assert_eq!(months, [("2026-03", 30), ("2026-04", 1)]);
    }

    #[test]
    fn a_short_day_is_its_own_month() {
        let readings = parse_text("a 10\nb 15\n").unwrap_or_default();
        assert_eq!(by_month(&readings).get("b"), Some(&5));
    }
}
