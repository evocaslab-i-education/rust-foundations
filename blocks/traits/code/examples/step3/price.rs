//! What the used units cost.

/// A way to count what the units of one period cost.
pub trait Price {
    fn cost(&self, units: u32) -> u64;

    fn label(&self) -> String;

    /// One line of the report. Every price gets this method without writing it.
    fn line(&self, units: u32) -> String {
        format!("{units} units cost {}", self.cost(units))
    }
}

/// The same price for every unit, in cents.
pub struct Flat {
    pub cents: u32,
}

impl Price for Flat {
    fn cost(&self, units: u32) -> u64 {
        u64::from(self.cents) * u64::from(units)
    }

    fn label(&self) -> String {
        format!("{} for each unit", self.cents)
    }
}

/// One price for the first `limit` units of a period and another for the rest, in cents.
pub struct Steps {
    pub low: u32,
    pub limit: u32,
    pub high: u32,
}

impl Price for Steps {
    fn cost(&self, units: u32) -> u64 {
        let cheap = units.min(self.limit);
        let rest = units - cheap;
        u64::from(self.low) * u64::from(cheap) + u64::from(self.high) * u64::from(rest)
    }

    fn label(&self) -> String {
        format!(
            "{} up to {} units, then {}",
            self.low, self.limit, self.high
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Flat, Price, Steps};

    #[test]
    fn a_flat_price_multiplies() {
        assert_eq!(Flat { cents: 26 }.cost(140), 3640);
    }

    #[test]
    fn steps_change_the_price_after_the_limit() {
        let steps = Steps {
            low: 20,
            limit: 100,
            high: 35,
        };
        assert_eq!(steps.cost(100), 2000);
        assert_eq!(steps.cost(101), 2035);
        assert_eq!(steps.line(140), "140 units cost 3400");
    }
}
