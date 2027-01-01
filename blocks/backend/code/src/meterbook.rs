//! Meterbook as a library that a command line and a server share.

pub mod day;
pub mod price;

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fs;
use std::io;

use day::Day;
use price::{Flat, Money, Price, Steps, Units};

/// An ordinary reading, or the first one of a new meter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Ordinary,
    NewMeter,
}

/// What the meter showed on a day.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub day: Day,
    pub value: u32,
    pub kind: Kind,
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

/// May `reading` follow `last`?
///
/// # Errors
///
/// Returns why not: it is smaller, or not later.
pub fn check_next(last: Option<&Reading>, reading: &Reading) -> Result<(), AppError> {
    match last {
        Some(last) if reading.day <= last.day => Err(AppError::NotLater(last.day.clone())),
        Some(last) if use_between(last, reading) == Use::WentDown => {
            Err(AppError::WentDown(last.value))
        }
        _ => Ok(()),
    }
}

/// Put `reading` at the end of the list, if it may follow the last one.
fn add(readings: &mut Vec<Reading>, reading: Reading) -> Result<(), AppError> {
    check_next(readings.last(), &reading)?;
    readings.push(reading);
    Ok(())
}

/// Why a line is not a reading.
#[derive(Debug, PartialEq)]
pub enum LineError {
    WrongWords,
    NotADay(String),
    NotANumber(String),
    NotNew(String),
}

fn reason(error: &LineError) -> String {
    match error {
        LineError::WrongWords => "expected a day, a value and maybe the word new".to_string(),
        LineError::NotADay(word) => {
            format!("`{word}` is not a day, write it as 2026-03-31")
        }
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
    NotLater(Day),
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
        AppError::NotLater(day) => format!("not added: there is already a reading of {day}"),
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
        | AppError::NotLater(_)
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
    let Some(day) = Day::parse(parts[0]) else {
        return Err(LineError::NotADay(parts[0].to_string()));
    };
    let Ok(value) = parts[1].parse::<u32>() else {
        return Err(LineError::NotANumber(parts[1].to_string()));
    };
    Ok(Reading { day, value, kind })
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

/// The use of each period, then the highest one.
#[must_use]
pub fn report(readings: &[Reading]) -> Vec<String> {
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
fn highest(readings: &[Reading]) -> Option<(&Day, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Use::Units(units) = use_between(&pair[0], &pair[1]) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((&pair[1].day, units));
            }
        }
    }
    best
}

/// The readings of a file.
///
/// # Errors
///
/// Returns why the file cannot be read, or its first line that is not a reading.
pub fn load(path: &str) -> Result<Vec<Reading>, AppError> {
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

/// The reading that `words` describe. The word `today` stands for the day.
fn parse_reading(words: &[String], clock: &dyn Clock) -> Result<Reading, AppError> {
    let mut words = words.to_vec();
    if !words.is_empty() && words[0] == "today" {
        words[0] = clock.today();
    }
    parse_line(&words.join(" ")).map_err(AppError::Input)
}

/// Read a whole number of cents, or units, that is a part of the price `word`.
fn parse_number(text: &str, word: &str) -> Result<u32, AppError> {
    text.parse::<u32>()
        .map_err(|_| AppError::Price(word.to_string()))
}

/// `26` is a flat price, `20/100/35` is a price in steps.
fn parse_price(word: &str) -> Result<Box<dyn Price>, AppError> {
    let parts: Vec<&str> = word.split('/').collect();
    match parts[..] {
        [each] => Ok(Box::new(Flat {
            each: Money(parse_number(each, word)?.into()),
        })),
        [low, limit, high] => Ok(Box::new(Steps {
            low: Money(parse_number(low, word)?.into()),
            limit: Units(parse_number(limit, word)?),
            high: Money(parse_number(high, word)?.into()),
        })),
        _ => Err(AppError::Price(word.to_string())),
    }
}

/// The units of each period and the day that ends it. Periods without units are left out.
fn uses(readings: &[Reading]) -> Vec<(&Day, u32)> {
    readings
        .windows(2)
        .filter_map(|pair| match use_between(&pair[0], &pair[1]) {
            Use::Units(units) => Some((&pair[1].day, units)),
            Use::NewMeter | Use::WentDown => None,
        })
        .collect()
}

fn total(readings: &[Reading], price: &dyn Price) -> Money {
    let cents = uses(readings)
        .iter()
        .map(|(_, units)| price.cost(Units(*units)).0)
        .sum();
    Money(cents)
}

/// One price: a line for each period. Several prices: the total of each and the cheapest.
fn show_cost(readings: &[Reading], prices: &[Box<dyn Price>]) -> Vec<String> {
    if prices.len() == 1 {
        return cost_lines(readings, prices[0].as_ref());
    }
    let mut lines = Vec::new();
    let mut best: Option<(Money, String)> = None;
    for price in prices {
        let money = total(readings, price.as_ref());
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
    lines
}

fn cost_lines(readings: &[Reading], price: &dyn Price) -> Vec<String> {
    let mut lines = vec![price.label()];
    for (day, units) in uses(readings) {
        lines.push(format!("{day}: {}", price.line(Units(units))));
    }
    lines.push(format!("total: {}", total(readings, price)));
    lines
}

/// The units of each month, `2026-03`. A period counts for the month in which it ends.
fn by_month(readings: &[Reading]) -> BTreeMap<&str, u32> {
    let mut months = BTreeMap::new();
    for (day, units) in uses(readings) {
        *months.entry(day.month()).or_insert(0) += units;
    }
    months
}

/// A line for each month, then the two months with the most units, the highest first.
fn show_months(readings: &[Reading]) -> Vec<String> {
    let months = by_month(readings);
    let mut lines: Vec<String> = months
        .iter()
        .map(|(month, units)| format!("{month}: {units}"))
        .collect();
    let mut order: Vec<(&str, u32)> = months.into_iter().collect();
    order.sort_by_key(|(_, units)| Reverse(*units));
    let names: Vec<&str> = order.iter().take(2).map(|(month, _)| *month).collect();
    lines.push(format!("most in: {}", names.join(", ")));
    lines
}

/// What the user wants, with everything it needs already checked.
enum Command {
    Report,
    Add(Reading),
    Cost(Vec<Box<dyn Price>>),
    Months,
}

/// Turn the words after the file name into a command. What is wrong is refused here.
fn parse_command(words: &[String], clock: &dyn Clock) -> Result<Command, AppError> {
    let Some((name, rest)) = words.split_first() else {
        return Ok(Command::Report);
    };
    match name.as_str() {
        "add" => Ok(Command::Add(parse_reading(rest, clock)?)),
        "cost" if !rest.is_empty() => {
            let prices: Result<Vec<_>, AppError> =
                rest.iter().map(|word| parse_price(word)).collect();
            Ok(Command::Cost(prices?))
        }
        "months" if rest.is_empty() => Ok(Command::Months),
        _ => Err(AppError::Usage),
    }
}

/// The lines to print.
///
/// # Errors
///
/// Returns what stopped the program; [`describe`] turns it into a text.
pub fn run(args: &[String], clock: &dyn Clock) -> Result<Vec<String>, AppError> {
    let Some((path, words)) = args.split_first() else {
        return Err(AppError::Usage);
    };
    let command = parse_command(words, clock)?;
    let mut readings = load(path)?;
    match command {
        Command::Report => Ok(report(&readings)),
        Command::Add(reading) => {
            add(&mut readings, reading)?;
            save(path, &readings)?;
            Ok(report(&readings))
        }
        Command::Cost(prices) => Ok(show_cost(&readings, &prices)),
        Command::Months => Ok(show_months(&readings)),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AppError, Clock, Money, Use, add, by_month, describe, exit_code, highest, load, parse_line,
        parse_price, parse_text, run, to_text, total, use_between, uses,
    };

    /// A clock that is broken: it does not answer with a day.
    struct NoClock;

    impl Clock for NoClock {
        fn today(&self) -> String {
            String::new()
        }
    }

    #[test]
    fn a_difference_has_one_of_three_meanings() -> Result<(), AppError> {
        let cases = [
            ("2026-01-01 10\n2026-01-15 15\n", Use::Units(5)),
            ("2026-01-01 10\n2026-01-15 10\n", Use::Units(0)),
            ("2026-01-01 10\n2026-01-15 9\n", Use::WentDown),
            ("2026-01-01 10\n2026-01-15 3 new\n", Use::NewMeter),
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
        let readings = parse_text("2026-01-01 10\n2026-01-15 15\n2026-02-01 20\n")?;
        let day = highest(&readings).map(|(day, _)| day.to_string());
        assert_eq!(day, Some("2026-01-15".to_string()));
        Ok(())
    }

    #[test]
    fn saved_text_reads_back() {
        let saved =
            parse_text("2026-01-01 100\n2026-01-15 5 new\n").map(|readings| to_text(&readings));
        assert_eq!(
            saved.ok().as_deref(),
            Some("2026-01-01 100\n2026-01-15 5 new\n")
        );
    }

    #[test]
    fn a_damaged_line_has_a_number_and_exit_code_2() {
        let error = parse_text("2026-01-01 100\n2026-01-15 1x\n").err();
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
            let readings = parse_text("2026-01-01 1200\n2026-01-15 1340\n2026-02-01 1490\n2026-02-15 5 new\n2026-03-01 65\n").ok()?;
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
        let readings = parse_text("2026-01-01 10\n2026-01-15 15\n2026-02-01 2 new\n2026-02-15 9\n")
            .unwrap_or_default();
        let uses: Vec<(String, u32)> = uses(&readings)
            .into_iter()
            .map(|(day, units)| (day.to_string(), units))
            .collect();
        assert_eq!(
            uses,
            [("2026-01-15".to_string(), 5), ("2026-02-15".to_string(), 7)]
        );
    }

    #[test]
    fn months_add_up_and_stay_in_order() {
        let text = "2026-02-20 10\n2026-03-01 15\n2026-03-20 40\n2026-04-02 41\n";
        let readings = parse_text(text).unwrap_or_default();
        let months: Vec<(&str, u32)> = by_month(&readings).into_iter().collect();
        assert_eq!(months, [("2026-03", 30), ("2026-04", 1)]);
    }

    #[test]
    fn a_new_reading_is_later_than_the_last() {
        let answer = |line: &str| {
            let mut readings = parse_text("2026-01-15 10\n").ok()?;
            let result = add(&mut readings, parse_line(line).ok()?);
            result.err().map(|error| describe(&error))
        };
        let refused = Some("not added: there is already a reading of 2026-01-15".to_string());
        assert_eq!(answer("2026-01-15 11"), refused);
        assert_eq!(answer("2025-12-31 11"), refused);
        assert_eq!(answer("2026-01-16 11"), None);
    }

    #[test]
    fn a_wrong_command_is_refused_before_the_file_is_read() {
        let code = |words: &[&str]| {
            let args: Vec<String> = words.iter().map(|word| (*word).to_string()).collect();
            run(&args, &NoClock).err().map(|error| exit_code(&error))
        };
        assert_eq!(code(&["no-such-file.txt"]), Some(1));
        for words in [
            vec![],
            vec!["no-such-file.txt", "sum"],
            vec!["no-such-file.txt", "cost"],
            vec!["no-such-file.txt", "cost", "x"],
            vec!["no-such-file.txt", "months", "3"],
            vec!["no-such-file.txt", "add", "today", "5"],
        ] {
            assert_eq!(code(&words), Some(2), "{words:?}");
        }
    }
}
