//! The units of three months, with bars when the feature `bars` is on.
//!
//! Run it with `cargo run -p tooling` and `cargo run -p tooling --features bars`.

/// One `#` for each full ten units.
#[cfg(feature = "bars")]
fn bar(units: usize) -> String {
    format!(" {}", "#".repeat(units / 10))
}

#[cfg(not(feature = "bars"))]
fn bar(_units: usize) -> String {
    String::new()
}

fn line(month: &str, units: usize) -> String {
    format!("{month}: {units}{}", bar(units))
}

fn main() {
    for (month, units) in [("2026-01", 62), ("2026-02", 123), ("2026-03", 131)] {
        println!("{}", line(month, units));
    }
}

#[cfg(test)]
mod tests {
    use super::line;

    #[test]
    #[cfg(not(feature = "bars"))]
    fn without_the_feature_there_are_no_bars() {
        assert_eq!(line("a", 62), "a: 62");
    }

    #[test]
    #[cfg(feature = "bars")]
    fn a_bar_has_a_mark_for_each_full_ten() {
        assert_eq!(line("a", 62), "a: 62 ######");
        assert_eq!(line("a", 9), "a: 9 ");
    }
}
