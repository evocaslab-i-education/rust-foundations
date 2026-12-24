//! Intro, step 2: the difference gets a name and a test.

fn used(before: u32, after: u32) -> u32 {
    after - before
}

fn main() {
    println!("used {}", used(1200, 1340));
}

#[cfg(test)]
mod tests {
    use super::used;

    #[test]
    fn counts_the_units_between_two_readings() {
        assert_eq!(used(1200, 1340), 140);
    }
}
