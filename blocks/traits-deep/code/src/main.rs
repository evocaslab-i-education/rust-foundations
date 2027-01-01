//! Examples of the deeper traits block: run them with `cargo run -p traits-deep`.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::{Add, Mul};
use std::rc::Rc;
use std::thread;

/// An operator is a trait: implement `Add`, and `+` works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Meters(u32);

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SquareMeters(u32);

/// The two sides and the result of `*` may be three different types.
impl Mul for Meters {
    type Output = SquareMeters;

    fn mul(self, other: Meters) -> SquareMeters {
        SquareMeters(self.0 * other.0)
    }
}

/// A list of our own type around somebody else's: now `Display` is allowed.
struct Route(Vec<String>);

impl Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(" -> "))
    }
}

/// A train in a timetable: the earlier one comes first, and at the same minute the lower number.
#[derive(Debug, PartialEq, Eq)]
struct Train {
    number: u32,
    minute: u32,
}

impl Ord for Train {
    fn cmp(&self, other: &Self) -> Ordering {
        self.minute
            .cmp(&other.minute)
            .then_with(|| self.number.cmp(&other.number))
    }
}

impl PartialOrd for Train {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A car plate: spaces do not matter, so `AA 1234` and `AA1234` are equal.
#[derive(Debug)]
struct Plate(String);

impl Plate {
    fn letters(&self) -> String {
        self.0.replace(' ', "")
    }
}

impl PartialEq for Plate {
    fn eq(&self, other: &Self) -> bool {
        self.letters() == other.letters()
    }
}

impl Eq for Plate {}

impl Hash for Plate {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.letters().hash(state);
    }
}

/// `scaled` returns `Self`, so it stays out of the method table; the rest works through `dyn`.
trait Shape {
    fn area(&self) -> u32;

    fn scaled(&self, times: u32) -> Self
    where
        Self: Sized;
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn scaled(&self, times: u32) -> Self {
        Square(self.0 * times)
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> u32 {
    let mut sum = 0;
    for shape in shapes {
        sum += shape.area();
    }
    sum
}

/// `?Sized` lifts the silent `Sized` bound, so a `str` or a `dyn Display` is accepted.
fn boxed_text<T: Display + ?Sized>(value: &T) -> String {
    format!("[{value}]")
}

/// A number that remembers what it identifies, at no cost while the program runs.
struct Id<T> {
    number: u32,
    kind: PhantomData<T>,
}

impl<T> Id<T> {
    fn new(number: u32) -> Self {
        Self {
            number,
            kind: PhantomData,
        }
    }
}

struct User;
struct Order;

fn greet(user: &Id<User>) -> String {
    format!("user {}", user.number)
}

fn ship(order: &Id<Order>) -> String {
    format!("order {}", order.number)
}

fn main() {
    println!("{:?} {:?}", Meters(2) + Meters(3), Meters(2) * Meters(3));

    let route = Route(vec!["Lviv".to_string(), "Kyiv".to_string()]);
    println!("{route}");

    let mut trains = [
        Train {
            number: 12,
            minute: 30,
        },
        Train {
            number: 7,
            minute: 30,
        },
        Train {
            number: 99,
            minute: 5,
        },
    ];
    trains.sort();
    println!("{:?}", trains.map(|train| train.number));

    let mut parked = HashSet::new();
    println!("{}", parked.insert(Plate("AA 1234".to_string())));
    println!("{}", parked.insert(Plate("AA1234".to_string())));

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2)), Box::new(Square(2).scaled(2))];
    println!("{}", total_area(&shapes));

    println!("{} {}", boxed_text("tea"), boxed_text(&7));
    println!("{}, {}", greet(&Id::new(7)), ship(&Id::new(7)));

    let shared = Rc::new(Meters(1));
    println!("in this thread: {shared:?}");
    let meters = *shared;
    let handle = thread::spawn(move || meters + meters);
    if let Ok(sum) = handle.join() {
        println!("from another thread: {sum:?}");
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fmt::Display;
    use std::marker::PhantomData;

    use super::{
        Id, Meters, Plate, Route, Shape, Square, SquareMeters, Train, User, boxed_text, greet,
        total_area,
    };

    #[test]
    fn operators_may_change_the_type() {
        assert_eq!(Meters(1) + Meters(2), Meters(3));
        assert_eq!(Meters(2) * Meters(3), SquareMeters(6));
    }

    #[test]
    fn an_own_type_around_a_vec_has_display() {
        let route = Route(vec!["a".to_string(), "b".to_string()]);
        assert_eq!(route.to_string(), "a -> b");
    }

    #[test]
    fn trains_sort_by_minute_then_number() {
        let train = |number, minute| Train { number, minute };
        let mut trains = vec![train(12, 30), train(7, 30), train(99, 5)];
        trains.sort();
        assert_eq!(trains, [train(99, 5), train(7, 30), train(12, 30)]);
    }

    #[test]
    fn equal_plates_go_into_a_set_once() {
        let mut parked = HashSet::new();
        assert!(parked.insert(Plate("AA 1234".to_string())));
        assert!(!parked.insert(Plate("AA1234".to_string())));
    }

    #[test]
    fn a_trait_with_a_sized_method_still_works_as_dyn() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(1).scaled(3))];
        assert_eq!(total_area(&shapes), 9);
    }

    #[test]
    fn values_of_unknown_size_are_accepted() {
        let value: &dyn Display = &7;
        assert_eq!(boxed_text(value), "[7]");
        assert_eq!(boxed_text("tea"), "[tea]");
    }

    #[test]
    fn a_marker_takes_no_space() {
        assert_eq!(greet(&Id::new(1)), "user 1");
        assert_eq!(size_of::<PhantomData<User>>(), 0);
        assert_eq!(size_of::<Id<User>>(), size_of::<u32>());
    }
}
