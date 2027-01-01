//! What the used units cost.

/// The same price for every unit, in cents.
pub struct Flat {
    pub cents: u32,
}

impl Flat {
    pub fn cost(&self, units: u32) -> u64 {
        u64::from(self.cents) * u64::from(units)
    }
}

#[cfg(test)]
mod tests {
    use super::Flat;

    #[test]
    fn a_flat_price_multiplies() {
        assert_eq!(Flat { cents: 26 }.cost(140), 3640);
    }
}
