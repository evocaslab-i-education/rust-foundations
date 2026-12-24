//! Examples of the traits block: run them with `cargo run -p traits`.

use std::fmt::{self, Display};
use std::marker::PhantomData;
use std::ops::{Add, Index};
use std::thread;

/// A behaviour that several types can share; `summary` has a default.
trait Animal {
    fn name(&self) -> String;

    fn sound(&self) -> &'static str;

    fn summary(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}

struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        String::from("Rex")
    }

    fn sound(&self) -> &'static str {
        "woof"
    }
}

struct Cat;

impl Animal for Cat {
    fn name(&self) -> String {
        String::from("Murka")
    }

    fn sound(&self) -> &'static str {
        "meow"
    }
}

/// Static dispatch: the compiler makes one copy of this function for each `A` it is called with.
fn announce<A: Animal>(animal: &A) -> String {
    animal.summary()
}

/// Dynamic dispatch: one function, the method is found through a table while the program runs.
fn chorus(animals: &[Box<dyn Animal>]) -> Vec<String> {
    animals.iter().map(|animal| animal.summary()).collect()
}

/// `?Sized` lifts the default `Sized` bound, so `str` and `[u8]` are accepted behind a reference.
fn size_of_referenced<T: ?Sized>(value: &T) -> usize {
    size_of_val(value)
}

/// A generic with two bounds written in a `where` clause.
fn largest_text<T>(values: &[T]) -> Option<String>
where
    T: PartialOrd + Display,
{
    let mut best: Option<&T> = None;
    for value in values {
        if best.is_none_or(|current| value > current) {
            best = Some(value);
        }
    }
    best.map(ToString::to_string)
}

/// An identifier that remembers what it identifies, at no cost at run time.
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

/// An operator is a trait: implement `Add` and `+` works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Meters(u32);

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

impl Display for Meters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} m", self.0)
    }
}

/// `Index` gives `[]`.
struct Week([&'static str; 7]);

impl Index<usize> for Week {
    type Output = str;

    fn index(&self, day: usize) -> &str {
        self.0[day % 7]
    }
}

/// Compiles only when `T` may move to another thread and be shared between threads.
fn assert_send_sync<T: Send + Sync>() {}

fn main() {
    println!("{}", announce(&Dog));
    println!("{}", announce(&Cat));
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
    println!("{:?}", chorus(&zoo));

    println!("str \"abc\" takes {} bytes", size_of_referenced("abc"));
    println!("largest: {:?}", largest_text(&[3, 9, 2]));

    let id: Id<User> = Id::new(7);
    println!("user {}, marker size {}", id.number, size_of_val(&id.kind));

    println!("{}", Meters(2) + Meters(3));
    let week = Week(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
    println!("{}", &week[8]);

    assert_send_sync::<Meters>();
    let handle = thread::spawn(|| Meters(1) + Meters(1));
    if let Ok(total) = handle.join() {
        println!("from a thread: {total}");
    }
}

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use super::{
        Animal, Cat, Dog, Id, Meters, User, Week, announce, assert_send_sync, chorus, largest_text,
        size_of_referenced,
    };

    #[test]
    fn default_and_dispatch() {
        assert_eq!(announce(&Dog), "Rex says woof");
        let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Cat)];
        assert_eq!(chorus(&zoo), ["Murka says meow"]);
    }

    #[test]
    fn unsized_values() {
        assert_eq!(size_of_referenced("abc"), 3);
        assert_eq!(size_of_referenced(&[1_u16, 2][..]), 4);
    }

    #[test]
    fn largest_of_any_displayable() {
        assert_eq!(largest_text(&["b", "a"]), Some(String::from("b")));
        assert_eq!(largest_text::<i32>(&[]), None);
    }

    #[test]
    fn phantom_takes_no_space() {
        let id: Id<User> = Id::new(1);
        assert_eq!(id.number, 1);
        assert_eq!(size_of::<PhantomData<User>>(), 0);
        assert_eq!(size_of::<Id<User>>(), size_of::<u32>());
    }

    #[test]
    fn operators() {
        assert_eq!(Meters(1) + Meters(2), Meters(3));
        assert_eq!(Meters(5).to_string(), "5 m");
        let week = Week(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]);
        assert_eq!(&week[7], "Mon");
        assert_send_sync::<Meters>();
    }
}
