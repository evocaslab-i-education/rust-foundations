//! Examples of the basics block: run them with `cargo run -p basics`.

/// Add up a slice of numbers, changing one local variable on the way.
fn total(values: &[i32]) -> i32 {
    let mut sum = 0;
    for value in values {
        sum += value;
    }
    sum
}

/// Name a temperature in degrees Celsius; `if` is an expression.
fn feel(celsius: i32) -> &'static str {
    if celsius < 10 {
        "cold"
    } else if celsius < 25 {
        "mild"
    } else {
        "hot"
    }
}

/// A shape: each variant carries its own data.
enum Shape {
    Square { side: u32 },
    Rectangle { width: u32, height: u32 },
}

/// The area of a shape; `match` has to cover every variant.
fn area(shape: &Shape) -> u32 {
    match *shape {
        Shape::Square { side } => side * side,
        Shape::Rectangle { width, height } => width * height,
    }
}

/// Borrow the text: the caller keeps the `String`.
fn length_in_chars(text: &str) -> usize {
    text.chars().count()
}

/// Take the `String` over, change it and give it back.
fn shout(mut text: String) -> String {
    text.push('!');
    text
}

fn main() {
    println!("total: {}", total(&[1, 2, 3]));
    println!("18 degrees is {}", feel(18));
    println!("square: {}", area(&Shape::Square { side: 3 }));
    println!(
        "rectangle: {}",
        area(&Shape::Rectangle {
            width: 2,
            height: 5
        })
    );
    let word = String::from("Привіт");
    println!(
        "{word}: {} chars, {} bytes",
        length_in_chars(&word),
        word.len()
    );
    println!("{}", shout(word));
}

#[cfg(test)]
mod tests {
    use super::{Shape, area, feel, length_in_chars, shout, total};

    #[test]
    fn total_adds_every_value() {
        assert_eq!(total(&[1, 2, 3]), 6);
        assert_eq!(total(&[]), 0);
    }

    #[test]
    fn feel_names_each_range() {
        assert_eq!(feel(9), "cold");
        assert_eq!(feel(10), "mild");
        assert_eq!(feel(25), "hot");
    }

    #[test]
    fn area_covers_both_shapes() {
        assert_eq!(area(&Shape::Square { side: 3 }), 9);
        assert_eq!(
            area(&Shape::Rectangle {
                width: 2,
                height: 5
            }),
            10
        );
    }

    #[test]
    fn chars_are_not_bytes() {
        assert_eq!(length_in_chars("Привіт"), 6);
        assert_eq!("Привіт".len(), 12);
    }

    #[test]
    fn shout_returns_the_changed_string() {
        assert_eq!(shout(String::from("hi")), "hi!");
    }
}
