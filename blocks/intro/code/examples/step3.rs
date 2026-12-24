//! Intro, step 3: the two readings come from the command line.

use std::env;

fn used(before: u32, after: u32) -> u32 {
    after - before
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("give two readings, for example: 1200 1340");
        return;
    }
    match (args[0].parse::<u32>(), args[1].parse::<u32>()) {
        (Ok(before), Ok(after)) => println!("used {}", used(before, after)),
        _ => eprintln!("a reading is a whole number, 0 or more"),
    }
}

#[cfg(test)]
mod tests {
    use super::used;

    #[test]
    fn counts_the_units_between_two_readings() {
        assert_eq!(used(1200, 1340), 140);
    }
}
