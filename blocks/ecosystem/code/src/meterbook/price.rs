//! What the used units cost.

use std::fmt;

/// An amount of money in cents, shown as `36.40`.
///
/// ```
/// use ecosystem::meterbook::price::Money;
///
/// assert_eq!(Money(9074).to_string(), "90.74");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u64);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

/// How much was used between two readings.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Units(pub u32);

/// A way to count what the units of one period cost.
pub trait Price {
    fn cost(&self, units: Units) -> Money;

    fn label(&self) -> String;

    /// One line of the report. Every price gets this method without writing it.
    fn line(&self, units: Units) -> String {
        format!("{} units cost {}", units.0, self.cost(units))
    }
}

/// The same price for every unit.
pub struct Flat {
    pub each: Money,
}

impl Price for Flat {
    fn cost(&self, units: Units) -> Money {
        Money(self.each.0 * u64::from(units.0))
    }

    fn label(&self) -> String {
        format!("{} for each unit", self.each.0)
    }
}

/// One price for the first `limit` units of a period and another for the rest.
pub struct Steps {
    pub low: Money,
    pub limit: Units,
    pub high: Money,
}

impl Price for Steps {
    fn cost(&self, units: Units) -> Money {
        let cheap = units.0.min(self.limit.0);
        let rest = units.0 - cheap;
        Money(self.low.0 * u64::from(cheap) + self.high.0 * u64::from(rest))
    }

    fn label(&self) -> String {
        format!(
            "{} up to {} units, then {}",
            self.low.0, self.limit.0, self.high.0
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Flat, Money, Price, Steps, Units};

    #[test]
    fn a_flat_price_multiplies() {
        assert_eq!(Flat { each: Money(26) }.cost(Units(140)), Money(3640));
    }

    #[test]
    fn steps_change_the_price_after_the_limit() {
        let steps = Steps {
            low: Money(20),
            limit: Units(100),
            high: Money(35),
        };
        assert_eq!(steps.cost(Units(100)), Money(2000));
        assert_eq!(steps.cost(Units(101)), Money(2035));
        assert_eq!(steps.line(Units(140)), "140 units cost 34.00");
    }

    #[test]
    fn money_always_has_two_digits_after_the_point() {
        assert_eq!(Money(3605).to_string(), "36.05");
        assert_eq!(Money(7).to_string(), "0.07");
    }
}
