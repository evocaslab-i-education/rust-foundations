//! Meterbook, first version: the units used between two meter readings.
//!
//! Run it with `cargo run -p intro -- 1200 1340`.

use std::env;

/// The units between two readings, or `None` when the second one is smaller.
fn used(before: u32, after: u32) -> Option<u32> {
    after.checked_sub(before)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("give two readings, for example: 1200 1340");
        return;
    }
    match (args[0].parse::<u32>(), args[1].parse::<u32>()) {
        (Ok(before), Ok(after)) => match used(before, after) {
            Some(units) => println!("used {units}"),
            None => eprintln!("the second reading is smaller than the first"),
        },
        _ => eprintln!("a reading is a whole number, 0 or more"),
    }
}

#[cfg(test)]
mod tests {
    use super::used;

    #[test]
    fn counts_the_units_between_two_readings() {
        assert_eq!(used(1200, 1340), Some(140));
        assert_eq!(used(1200, 1200), Some(0));
    }

    #[test]
    fn a_smaller_second_reading_has_no_answer() {
        assert_eq!(used(1340, 1200), None);
    }
}
