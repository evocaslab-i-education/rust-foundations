//! The settings: read once, at the start, and checked there.

use std::fmt;
use std::net::SocketAddr;
use std::str::FromStr;
use std::time::Duration;

/// Everything that can be set from outside.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub address: SocketAddr,
    pub database: String,
    /// How long one request may take.
    pub timeout: Duration,
}

/// A variable whose value cannot be used.
#[derive(Debug, PartialEq)]
pub struct BadSetting {
    pub name: &'static str,
    pub value: String,
    pub expected: &'static str,
}

impl fmt::Display for BadSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let BadSetting {
            name,
            value,
            expected,
        } = self;
        write!(f, "{name} is `{value}`, expected {expected}")
    }
}

impl Settings {
    /// `lookup` finds the value of a variable: the environment in the program, a closure in a test.
    pub fn read(lookup: impl Fn(&str) -> Option<String>) -> Result<Settings, BadSetting> {
        let address = value(
            &lookup,
            "METERBOOK__ADDRESS",
            SocketAddr::from(([127, 0, 0, 1], 3000)),
            "an address such as 127.0.0.1:3000",
        )?;
        let seconds = value(
            &lookup,
            "METERBOOK__TIMEOUT_SECONDS",
            5,
            "a number from 1 to 60",
        )?;
        if !(1..=60).contains(&seconds) {
            return Err(BadSetting {
                name: "METERBOOK__TIMEOUT_SECONDS",
                value: seconds.to_string(),
                expected: "a number from 1 to 60",
            });
        }
        Ok(Settings {
            address,
            database: lookup("METERBOOK__DATABASE").unwrap_or_else(|| "readings.db".to_string()),
            timeout: Duration::from_secs(seconds),
        })
    }
}

/// The value of one variable, or `default` if it is not set. A bad value is never replaced silently.
fn value<T: FromStr>(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &'static str,
    default: T,
    expected: &'static str,
) -> Result<T, BadSetting> {
    let Some(value) = lookup(name) else {
        return Ok(default);
    };
    value.parse().map_err(|_| BadSetting {
        name,
        value,
        expected,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Settings;

    #[test]
    fn without_variables_the_defaults_count() {
        let settings = Settings::read(|_| None).expect("good defaults");
        assert_eq!(settings.address.to_string(), "127.0.0.1:3000");
        assert_eq!(settings.database, "readings.db");
        assert_eq!(settings.timeout, Duration::from_secs(5));
    }

    #[test]
    fn a_bad_value_is_named() {
        for (name, value) in [
            ("METERBOOK__ADDRESS", "localhost"),
            ("METERBOOK__TIMEOUT_SECONDS", "soon"),
            ("METERBOOK__TIMEOUT_SECONDS", "0"),
            ("METERBOOK__TIMEOUT_SECONDS", "61"),
        ] {
            let error = Settings::read(|asked| (asked == name).then(|| value.to_string()))
                .expect_err("a bad value");
            assert_eq!((error.name, error.value.as_str()), (name, value));
        }
    }
}
