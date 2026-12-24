//! Examples of the ownership block: run them with `cargo run -p ownership`.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

/// A point is small and has no owned memory, so it can be `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

/// Takes the vector over and drops it at the end of the function.
fn consume(values: Vec<i32>) -> i32 {
    values.into_iter().sum()
}

/// Borrows mutably: the caller keeps the vector and sees the change.
fn add_total(values: &mut Vec<i32>) {
    let total = values.iter().sum();
    values.push(total);
}

/// The result borrows from the input, so it cannot outlive it.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or("")
}

/// Two inputs, one output: the signature has to say where the result comes from.
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if right.len() > left.len() {
        right
    } else {
        left
    }
}

/// A recursive type needs `Box`: without it its size would be infinite.
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + sum(rest),
        List::Nil => 0,
    }
}

/// Count how many owners a value has after two cheap `Rc` clones.
fn owners() -> usize {
    let name = Rc::new(String::from("shared"));
    let second = Rc::clone(&name);
    let third = Rc::clone(&name);
    let count = Rc::strong_count(&name);
    drop((second, third));
    count
}

/// `Arc` lets several threads own the same data.
fn sum_in_threads(values: Vec<u64>) -> u64 {
    let shared = Arc::new(values);
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let shared = Arc::clone(&shared);
            thread::spawn(move || shared.iter().sum::<u64>())
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().unwrap_or(0))
        .sum()
}

/// Change data behind a shared reference: the borrow rules are checked while the program runs.
struct Journal {
    reads: Cell<u32>,
    lines: RefCell<Vec<String>>,
}

impl Journal {
    fn add(&self, line: &str) {
        self.lines.borrow_mut().push(line.to_owned());
    }

    fn count(&self) -> usize {
        self.reads.set(self.reads.get() + 1);
        self.lines.borrow().len()
    }
}

/// Copy only when there is something to change.
fn without_tabs(text: &str) -> Cow<'_, str> {
    if text.contains('\t') {
        Cow::Owned(text.replace('\t', " "))
    } else {
        Cow::Borrowed(text)
    }
}

/// An age that is known to be plausible.
#[derive(Debug)]
struct Age(u8);

impl TryFrom<i64> for Age {
    type Error = String;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match u8::try_from(value) {
            Ok(age) if age <= 130 => Ok(Self(age)),
            _ => Err(format!("{value} is not an age")),
        }
    }
}

/// Accepts `String`, `&str` and anything else that can be viewed as text.
fn count_bytes(text: impl AsRef<str>) -> usize {
    text.as_ref().len()
}

fn main() {
    let origin = Point { x: 0, y: 0 };
    let copy = origin;
    println!("{origin:?} and {copy:?} are both usable");

    let numbers = vec![1, 2, 3];
    let mut own = numbers.clone();
    println!("sum of the consumed values: {}", consume(numbers));
    add_total(&mut own);
    println!("with total: {own:?}, middle: {:?}", &own[1..3]);

    let poem = String::from("first\nsecond");
    println!("{}", first_line(&poem));
    println!("{}", longest("short", "a longer one"));

    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("list sum: {}", sum(&list));
    println!("owners: {}", owners());
    println!("sum from two threads: {}", sum_in_threads(vec![1, 2, 3]));

    let journal = Journal {
        reads: Cell::new(0),
        lines: RefCell::new(Vec::new()),
    };
    journal.add("started");
    println!("lines: {}", journal.count());
    println!("reads: {}", journal.reads.get());

    println!("{}", without_tabs("a\tb"));
    match Age::try_from(200) {
        Ok(Age(years)) => println!("age {years}"),
        Err(message) => println!("{message}"),
    }
    println!("{} and {}", count_bytes("hi"), count_bytes(poem));
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::cell::{Cell, RefCell};

    use super::{
        Age, Journal, List, Point, add_total, consume, count_bytes, first_line, longest, owners,
        sum, sum_in_threads, without_tabs,
    };

    #[test]
    fn copy_types_stay_usable() {
        let point = Point { x: 1, y: 2 };
        let copy = point;
        assert_eq!(point, copy);
    }

    #[test]
    fn moved_and_borrowed_vectors() {
        assert_eq!(consume(vec![1, 2]), 3);
        let mut values = vec![1, 2, 3];
        add_total(&mut values);
        assert_eq!(values, [1, 2, 3, 6]);
    }

    #[test]
    fn results_borrow_from_inputs() {
        assert_eq!(first_line("a\nb"), "a");
        assert_eq!(first_line(""), "");
        assert_eq!(longest("ab", "abc"), "abc");
        assert_eq!(longest("ab", "cd"), "ab");
    }

    #[test]
    fn boxed_list_has_a_sum() {
        let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
        assert_eq!(sum(&list), 3);
    }

    #[test]
    fn rc_and_arc_share() {
        assert_eq!(owners(), 3);
        assert_eq!(sum_in_threads(vec![1, 2, 3]), 12);
    }

    #[test]
    fn cells_change_through_shared_references() {
        let journal = Journal {
            reads: Cell::new(0),
            lines: RefCell::new(Vec::new()),
        };
        journal.add("a");
        assert_eq!(journal.count(), 1);
        assert_eq!(journal.reads.get(), 1);
    }

    #[test]
    fn cow_borrows_when_it_can() {
        assert!(matches!(without_tabs("a b"), Cow::Borrowed(_)));
        assert_eq!(without_tabs("a\tb"), "a b");
    }

    #[test]
    fn conversions() {
        assert!(Age::try_from(30).is_ok_and(|age| age.0 == 30));
        assert!(Age::try_from(-1).is_err());
        assert!(Age::try_from(131).is_err());
        assert_eq!(count_bytes(String::from("abc")), 3);
    }
}
