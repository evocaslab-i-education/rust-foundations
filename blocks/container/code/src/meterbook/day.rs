//! A day that has been checked.

use std::fmt;

/// A day of the calendar, written as `2026-03-31`. The only way to get one is [`Day::parse`].
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Day(String);

impl Day {
    /// `None` when `text` is not written like `2026-03-31`, or when there is no such day.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('-').collect();
        let [year, month, day] = parts[..] else {
            return None;
        };
        let year = number(year, 4)?;
        let month = number(month, 2)?;
        let day = number(day, 2)?;
        if day == 0 || day > days_in(year, month)? {
            return None;
        }
        Some(Self(text.to_string()))
    }

    /// The month of this day, `2026-03`.
    #[must_use]
    pub fn month(&self) -> &str {
        &self.0[..7]
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A number of exactly `length` digits.
fn number(text: &str, length: usize) -> Option<u32> {
    if text.len() != length || !text.chars().all(|sign| sign.is_ascii_digit()) {
        return None;
    }
    text.parse::<u32>().ok()
}

fn days_in(year: u32, month: u32) -> Option<u32> {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => Some(29),
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Day;

    #[test]
    fn only_real_days_in_one_form() {
        let cases = [
            ("2026-03-31", true),
            ("2026-04-31", false),
            ("2028-02-29", true),
            ("2026-02-29", false),
            ("2100-02-29", false),
            ("2026-13-01", false),
            ("2026-00-01", false),
            ("2026-01-00", false),
            ("2026-1-05", false),
            ("+026-01-05", false),
            ("05.01.2026", false),
            ("2026-01-05-", false),
            ("", false),
        ];
        for (text, expected) in cases {
            assert_eq!(Day::parse(text).is_some(), expected, "{text:?}");
        }
    }

    fn day(text: &str) -> Day {
        Day::parse(text).expect("a real day")
    }

    #[test]
    fn a_later_day_is_greater() {
        assert!(day("2026-02-28") < day("2026-10-01"));
        assert!(day("2025-12-31") < day("2026-01-01"));
    }
}
