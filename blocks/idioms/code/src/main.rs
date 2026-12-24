//! Examples of the idioms block: run them with `cargo run -p idioms`.

use std::marker::PhantomData;
use std::mem;

/// Newtypes: both wrap a `u64`, but one cannot be passed where the other is expected.
#[derive(Debug, Clone, Copy)]
struct UserId(u64);

#[derive(Debug, Clone, Copy)]
struct OrderId(u64);

fn order_label(user: UserId, order: OrderId) -> String {
    format!("user {} order {}", user.0, order.0)
}

/// Typestate: the state of a door is part of its type.
struct Open;
struct Closed;

struct Door<State> {
    openings: u32,
    state: PhantomData<State>,
}

impl Door<Closed> {
    fn open(self) -> Door<Open> {
        Door {
            openings: self.openings + 1,
            state: PhantomData,
        }
    }
}

impl Door<Open> {
    fn close(self) -> Door<Closed> {
        Door {
            openings: self.openings,
            state: PhantomData,
        }
    }
}

/// A builder: optional settings with defaults, checked once in `build`.
#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
}

#[derive(Default)]
struct ServerBuilder {
    host: Option<String>,
    port: Option<u16>,
}

impl ServerBuilder {
    fn host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }

    fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    fn build(self) -> Server {
        Server {
            host: self.host.unwrap_or_else(|| String::from("localhost")),
            port: self.port.unwrap_or(8080),
        }
    }
}

/// `mem::take` moves a field out of `&mut self` and leaves the default behind.
struct Queue {
    pending: Vec<String>,
}

impl Queue {
    fn drain_all(&mut self) -> Vec<String> {
        mem::take(&mut self.pending)
    }
}

/// `mem::replace` swaps in a new value and gives back the old one.
#[derive(Debug, PartialEq)]
enum Task {
    Running(String),
    Finished(String),
}

impl Task {
    fn finish(&mut self) {
        let old = mem::replace(self, Task::Finished(String::new()));
        *self = match old {
            Task::Running(name) | Task::Finished(name) => Task::Finished(name),
        };
    }
}

/// `impl Trait` as a parameter: any iterator of numbers. The return type is concrete.
fn sum_all(numbers: impl IntoIterator<Item = u32>) -> u32 {
    numbers.into_iter().sum()
}

/// `impl Trait` as a result: one concrete type that the caller cannot name.
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

/// Generic in, concrete out.
fn join(parts: &[impl AsRef<str>]) -> String {
    parts
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Code in other crates must add a `_` arm when it matches this.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
enum Color {
    Red,
    Green,
}

/// No `_` arm: a new variant stops the build here until it is handled.
fn code(color: Color) -> &'static str {
    match color {
        Color::Red => "R",
        Color::Green => "G",
    }
}

/// A sealed trait: only this module can implement `Unit`.
mod units {
    mod private {
        pub trait Sealed {}
    }

    pub trait Unit: private::Sealed {
        const METERS: f64;
    }

    pub struct Kilometers;

    impl private::Sealed for Kilometers {}

    impl Unit for Kilometers {
        const METERS: f64 = 1000.0;
    }
}

fn to_meters<U: units::Unit>(value: f64) -> f64 {
    value * U::METERS
}

fn main() {
    println!("{}", order_label(UserId(1), OrderId(42)));

    let door: Door<Closed> = Door {
        openings: 0,
        state: PhantomData,
    };
    let door = door.open().close();
    println!("opened {} time(s)", door.openings);

    let server = ServerBuilder::default()
        .host("example.org")
        .port(443)
        .build();
    println!("{}:{}", server.host, server.port);

    let mut queue = Queue {
        pending: vec![String::from("a")],
    };
    println!("drained {:?}, left {:?}", queue.drain_all(), queue.pending);
    let mut task = Task::Running(String::from("report"));
    task.finish();
    println!("{task:?}");

    println!("sum: {}", sum_all(evens(10)));
    println!("{}", join(&["x", "y"]));
    println!("{}{}", code(Color::Red), code(Color::Green));
    println!("{} m", to_meters::<units::Kilometers>(1.5));
}

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;

    use super::{
        Closed, Color, Door, OrderId, Queue, ServerBuilder, Task, UserId, code, evens, join,
        order_label, sum_all, to_meters, units,
    };

    #[test]
    fn newtypes_keep_ids_apart() {
        assert_eq!(order_label(UserId(1), OrderId(2)), "user 1 order 2");
    }

    #[test]
    fn typestate_counts_openings() {
        let door: Door<Closed> = Door {
            openings: 0,
            state: PhantomData,
        };
        assert_eq!(door.open().close().open().openings, 2);
    }

    #[test]
    fn builder_has_defaults() {
        let server = ServerBuilder::default().build();
        assert_eq!((server.host.as_str(), server.port), ("localhost", 8080));
        let server = ServerBuilder::default().host("h").port(1).build();
        assert_eq!((server.host.as_str(), server.port), ("h", 1));
    }

    #[test]
    fn take_and_replace() {
        let mut queue = Queue {
            pending: vec![String::from("a")],
        };
        assert_eq!(queue.drain_all(), ["a"]);
        assert_eq!(queue.drain_all(), Vec::<String>::new());
        let mut task = Task::Running(String::from("r"));
        task.finish();
        assert_eq!(task, Task::Finished(String::from("r")));
    }

    #[test]
    fn impl_trait_and_generics() {
        assert_eq!(sum_all(evens(10)), 20);
        assert_eq!(join(&[String::from("a"), String::from("b")]), "a, b");
    }

    #[test]
    fn matches_and_sealed_trait() {
        assert_eq!(code(Color::Green), "G");
        assert!((to_meters::<units::Kilometers>(2.0) - 2000.0).abs() < f64::EPSILON);
    }
}
