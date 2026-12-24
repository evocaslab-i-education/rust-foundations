//! Examples of the deeper ownership block: run them with `cargo run -p ownership-deep`.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::thread;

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
    let poem = String::from("first\nsecond");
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
        Age, Journal, List, count_bytes, longest, owners, sum, sum_in_threads, without_tabs,
    };

    #[test]
    fn results_borrow_from_inputs() {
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
