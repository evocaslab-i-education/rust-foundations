//! Basics, step 1: a reading has a day and a value.

struct Reading {
    day: String,
    value: u32,
}

fn main() {
    let first = Reading {
        day: String::from("2026-01-31"),
        value: 1200,
    };
    println!("{}: {}", first.day, first.value);
}

#[cfg(test)]
mod tests {
    #[test]
    fn runs() {
        super::main();
    }
}
