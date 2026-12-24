//! Basics, step 2: a list of readings, and a loop over neighbours.

struct Reading {
    day: String,
    value: u32,
}

fn report(readings: &[Reading]) {
    for pair in readings.windows(2) {
        let previous = &pair[0];
        let next = &pair[1];
        match next.value.checked_sub(previous.value) {
            Some(units) => println!("{} .. {}: used {units}", previous.day, next.day),
            None => println!("{} .. {}: the reading went down", previous.day, next.day),
        }
    }
    match highest(readings) {
        Some((day, units)) => println!("highest: {units} units, up to {day}"),
        None => println!("nothing to compare yet"),
    }
}

fn highest(readings: &[Reading]) -> Option<(String, u32)> {
    let mut best = None;
    for pair in readings.windows(2) {
        if let Some(units) = pair[1].value.checked_sub(pair[0].value) {
            let is_higher = match best {
                Some((_, most)) => units > most,
                None => true,
            };
            if is_higher {
                best = Some((pair[1].day.clone(), units));
            }
        }
    }
    best
}

fn reading(day: &str, value: u32) -> Reading {
    Reading {
        day: day.to_string(),
        value,
    }
}

fn main() {
    let readings = vec![
        reading("2026-01-31", 1200),
        reading("2026-02-28", 1340),
        reading("2026-03-31", 1490),
    ];
    report(&readings);
}

#[cfg(test)]
mod tests {
    use super::{highest, reading};

    #[test]
    fn finds_the_highest_period() {
        let readings = [reading("a", 1), reading("b", 3), reading("c", 10)];
        assert_eq!(highest(&readings), Some(("c".to_string(), 7)));
        assert_eq!(highest(&[]), None);
    }
}
