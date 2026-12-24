//! Examples of the errors-deep block: run them with `cargo run -p errors-deep`.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use std::process::ExitCode;

use anyhow::{Context, Result, bail, ensure};

/// A custom error written by hand: `Debug`, `Display` and `Error`.
#[derive(Debug)]
enum AgeError {
    NotANumber(ParseIntError),
    TooBig(u32),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgeError::NotANumber(_) => write!(f, "the age is not a number"),
            AgeError::TooBig(age) => write!(f, "{age} is too old"),
        }
    }
}

impl Error for AgeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AgeError::NotANumber(cause) => Some(cause),
            AgeError::TooBig(_) => None,
        }
    }
}

/// `From` is what lets `?` turn a `ParseIntError` into an `AgeError`.
impl From<ParseIntError> for AgeError {
    fn from(cause: ParseIntError) -> Self {
        AgeError::NotANumber(cause)
    }
}

fn parse_age(text: &str) -> Result<u32, AgeError> {
    let age: u32 = text.trim().parse()?;
    if age > 130 {
        return Err(AgeError::TooBig(age));
    }
    Ok(age)
}

/// The same kind of error, derived with `thiserror`.
#[derive(Debug, thiserror::Error)]
enum QuantityError {
    #[error("the quantity is not a number")]
    NotANumber(#[from] ParseIntError),
    #[error("the quantity must be above zero")]
    Zero,
}

fn parse_quantity(text: &str) -> Result<u32, QuantityError> {
    match text.parse()? {
        0 => Err(QuantityError::Zero),
        quantity => Ok(quantity),
    }
}

/// `ok_or_else` builds the message only when there is no `=`.
fn key(line: &str) -> std::result::Result<&str, String> {
    let (key, _) = line
        .split_once('=')
        .ok_or_else(|| format!("no `=` in {line}"))?;
    Ok(key)
}

/// `collect` stops at the first error.
fn quantities(text: &str) -> std::result::Result<Vec<u32>, QuantityError> {
    text.split_whitespace().map(parse_quantity).collect()
}

/// The messages of an error and of all its causes.
fn chain(error: &dyn Error) -> Vec<String> {
    std::iter::successors(Some(error), |current| (*current).source())
        .map(ToString::to_string)
        .collect()
}

/// In an application `anyhow` collects errors of any type and adds context.
fn order(text: &str) -> Result<u32> {
    let (count, item) = text.split_once(' ').context("expected `<count> <item>`")?;
    let count = parse_quantity(count).with_context(|| format!("bad order for {item}"))?;
    ensure!(count <= 10, "at most 10 {item} per order");
    if item.is_empty() {
        bail!("no item named");
    }
    Ok(count)
}

fn run(input: &str) -> Result<()> {
    let count = order(input)?;
    println!("ordered {count}");
    Ok(())
}

fn main() -> ExitCode {
    println!("{:?} {:?}", key("port=80"), quantities("1 2"));
    match parse_age("17") {
        Ok(age) => println!("age {age}"),
        Err(error) => println!("{error}"),
    }
    if let Err(error) = parse_age("x") {
        println!("{:?}", chain(&error));
    }
    if let Err(error) = run("0 tea") {
        // `{:#}` prints the context and all causes on one line.
        println!("error: {error:#}");
    }
    match run("2 tea") {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AgeError, chain, key, order, parse_age, parse_quantity, quantities, run};

    #[test]
    fn custom_error_variants() {
        assert!(matches!(parse_age("200"), Err(AgeError::TooBig(200))));
        assert!(matches!(parse_age("x"), Err(AgeError::NotANumber(_))));
        assert!(parse_age(" 5 ").is_ok_and(|age| age == 5));
    }

    #[test]
    fn chain_keeps_the_cause() {
        let messages = parse_age("x").map_err(|error| chain(&error));
        assert_eq!(
            messages,
            Err(vec![
                String::from("the age is not a number"),
                String::from("invalid digit found in string"),
            ])
        );
    }

    #[test]
    fn derived_error_messages() {
        let message = parse_quantity("0").map_err(|error| error.to_string());
        assert_eq!(
            message,
            Err(String::from("the quantity must be above zero"))
        );
    }

    #[test]
    fn helpers() {
        assert_eq!(key("port=80"), Ok("port"));
        assert_eq!(key("port"), Err(String::from("no `=` in port")));
        assert!(quantities("1 2").is_ok_and(|all| all == [1, 2]));
        assert!(quantities("1 0 x").is_err());
    }

    #[test]
    fn anyhow_adds_context() {
        let message = order("0 tea").map_err(|error| format!("{error:#}"));
        assert_eq!(
            message,
            Err(String::from(
                "bad order for tea: the quantity must be above zero"
            ))
        );
        assert!(order("tea").is_err());
        assert!(order("11 tea").is_err());
        assert!(run("2 tea").is_ok());
    }
}
