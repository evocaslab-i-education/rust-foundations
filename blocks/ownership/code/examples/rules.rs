//! Small demos of the rules of ownership: `cargo run -p ownership --example rules`.

/// A day of a month: two numbers and no owned memory, so it can be `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Day {
    month: u8,
    day: u8,
}

/// Takes the vector over and drops it at the end of the function.
fn sum_and_drop(values: Vec<u32>) -> u32 {
    values.into_iter().sum()
}

/// Borrows mutably: the caller keeps the vector and sees the change.
fn add_total(values: &mut Vec<u32>) {
    let total = values.iter().sum();
    values.push(total);
}

/// A slice of text: the result is a part of the input, not a copy.
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let day = Day { month: 1, day: 31 };
    let copy = day;
    println!("{day:?} and {copy:?} are both usable");

    let name = String::from("kitchen");
    let second = name.clone();
    let moved = name;
    println!("{moved} and {second} are two separate texts");

    let mut own = vec![1, 2, 3];
    println!(
        "sum of the values given away: {}",
        sum_and_drop(own.clone())
    );
    add_total(&mut own);
    println!("with total: {own:?}, middle: {:?}", &own[1..3]);

    println!("first word: {}", first_word("water meter"));

    let mut list = Vec::with_capacity(3);
    list.extend([1200, 1340, 1490]);
    println!("length {}, capacity {}", list.len(), list.capacity());
    list.push(1600);
    println!("length {}, capacity {}", list.len(), list.capacity());
}

#[cfg(test)]
mod tests {
    use super::{Day, add_total, first_word, main, sum_and_drop};

    #[test]
    fn copy_types_stay_usable() {
        let day = Day { month: 2, day: 1 };
        let copy = day;
        assert_eq!(day, copy);
    }

    #[test]
    fn given_and_borrowed_vectors() {
        assert_eq!(sum_and_drop(vec![1, 2]), 3);
        let mut values = vec![1, 2, 3];
        add_total(&mut values);
        assert_eq!(values, [1, 2, 3, 6]);
    }

    #[test]
    fn a_slice_is_a_part_of_the_text() {
        assert_eq!(first_word("water meter"), "water");
        assert_eq!(first_word(""), "");
        main();
    }
}
