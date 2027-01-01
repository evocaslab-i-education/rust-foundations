//! Hands the readings of Meterbook on to other programs, with four crates that do most of the work.
//!
//! Run it with `cargo run -p ecosystem -- blocks/ecosystem/code/data/readings.txt --format json`.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use ecosystem::meterbook::{Kind, Reading, describe, load};
use jiff::civil::Date;
use serde::Serialize;

/// Export the readings of a meter, one entry for each period between two readings.
#[derive(Debug, Parser)]
struct Cli {
    /// The file with the readings
    file: PathBuf,
    /// Leave out periods that begin before this day, for example 2026-03-01
    #[arg(long)]
    from: Option<Date>,
    /// How to write the result
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
}

#[derive(Debug, Clone, Copy, PartialEq, ValueEnum)]
enum Format {
    /// Lines for people
    Text,
    /// For other programs
    Json,
    /// For a spreadsheet
    Csv,
}

/// What was used between two readings.
#[derive(Debug, PartialEq, Serialize)]
struct Period {
    from: Date,
    to: Date,
    days: i32,
    /// `None` when the meter was changed or went down: then nobody knows.
    #[serde(skip_serializing_if = "Option::is_none")]
    units: Option<u32>,
}

impl Period {
    fn between(previous: &Reading, next: &Reading) -> Result<Period, jiff::Error> {
        let from: Date = previous.day.to_string().parse()?;
        let to: Date = next.day.to_string().parse()?;
        let units = match next.kind {
            Kind::NewMeter => None,
            Kind::Ordinary => next.value.checked_sub(previous.value),
        };
        Ok(Period {
            from,
            to,
            days: from.until(to)?.get_days(),
            units,
        })
    }

    /// The average, if there is one: not for a new meter, and not for two readings of one day.
    fn per_day(&self) -> Option<f64> {
        self.units
            .filter(|_| self.days > 0)
            .map(|units| f64::from(units) / f64::from(self.days))
    }
}

fn periods(readings: &[Reading], from: Option<Date>) -> Result<Vec<Period>, jiff::Error> {
    let mut periods = readings
        .windows(2)
        .map(|pair| Period::between(&pair[0], &pair[1]))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(first) = from {
        periods.retain(|period| period.from >= first);
    }
    Ok(periods)
}

fn write_text(periods: &[Period]) -> String {
    periods
        .iter()
        .map(|period| {
            let from = period.from.strftime("%d %b");
            let days = period.days;
            match period.per_day() {
                Some(units) => format!("{from}, {days} days: {units:.1} a day\n"),
                None => format!("{from}, {days} days: unknown\n"),
            }
        })
        .collect()
}

fn write_csv(periods: &[Period]) -> String {
    let mut lines = vec!["from,to,days,units".to_string()];
    for period in periods {
        let units = period
            .units
            .map_or(String::new(), |units| units.to_string());
        lines.push(format!(
            "{},{},{},{units}",
            period.from, period.to, period.days
        ));
    }
    lines.join("\n") + "\n"
}

fn run(cli: &Cli) -> Result<String, String> {
    let readings = load(&cli.file.to_string_lossy()).map_err(|error| describe(&error))?;
    let periods = periods(&readings, cli.from).map_err(|error| error.to_string())?;
    match cli.format {
        Format::Text => Ok(write_text(&periods)),
        Format::Csv => Ok(write_csv(&periods)),
        Format::Json => serde_json::to_string_pretty(&periods)
            .map(|json| json + "\n")
            .map_err(|error| error.to_string()),
    }
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory, Parser};
    use ecosystem::meterbook::day::Day;
    use ecosystem::meterbook::{Kind, Reading};
    use jiff::civil::date;

    use super::{Cli, Format, periods, write_csv, write_text};

    fn readings() -> Vec<Reading> {
        let reading = |day: &str, value, kind| Reading {
            day: Day::parse(day).expect("a day"),
            value,
            kind,
        };
        vec![
            reading("2028-02-15", 100, Kind::Ordinary),
            reading("2028-03-01", 130, Kind::Ordinary),
            reading("2028-03-11", 5, Kind::NewMeter),
        ]
    }

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn arguments_become_types() {
        let cli = Cli::try_parse_from(["export", "a.txt", "--from", "2026-03-01"]).expect("good");
        assert_eq!(cli.from, Some(date(2026, 3, 1)));
        assert_eq!(cli.format, Format::Text);
        for wrong in [
            &["export"][..],
            &["export", "a.txt", "--from", "2026-02-30"],
            &["export", "a.txt", "--format", "xml"],
        ] {
            assert!(Cli::try_parse_from(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_leap_day_counts() {
        let all = periods(&readings(), None).expect("days");
        assert_eq!((all[0].days, all[0].units), (15, Some(30)));
        assert_eq!((all[1].days, all[1].units), (10, None));
        let late = periods(&readings(), Some(date(2028, 3, 1))).expect("days");
        assert_eq!(late, all[1..]);
    }

    #[test]
    fn three_forms_of_the_same_periods() {
        let all = periods(&readings(), None).expect("days");
        assert_eq!(
            write_text(&all),
            "15 Feb, 15 days: 2.0 a day\n01 Mar, 10 days: unknown\n"
        );
        assert_eq!(
            write_csv(&all),
            "from,to,days,units\n2028-02-15,2028-03-01,15,30\n2028-03-01,2028-03-11,10,\n"
        );
        let json = serde_json::to_value(&all).expect("JSON");
        assert_eq!(
            json,
            serde_json::json!([
                {"from": "2028-02-15", "to": "2028-03-01", "days": 15, "units": 30},
                {"from": "2028-03-01", "to": "2028-03-11", "days": 10},
            ])
        );
    }
}
