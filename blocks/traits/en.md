# Traits and types

> **You need first:** [Ownership, deeper](../ownership-deep/en.md).

A trait names a behaviour that types can have. Generics let you write code once for every type with that behaviour.
The examples are in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p traits
cargo test -p traits
```

A **module** (`mod name { ... }`) groups code. What is inside is private: other modules see only what is marked `pub`.
This holds for functions, types and the fields of a struct.

## Traits

```rust
trait Animal {
    fn name(&self) -> String;
    fn greet(&self) -> String {          // default method
        format!("I am {}", self.name())
    }
}
struct Dog;
impl Animal for Dog {
    fn name(&self) -> String { String::from("Rex") }
}
```

`impl Trait for Type` provides the required methods. A trait method is callable only when the trait is in scope;
otherwise you get E0599 (no method found) with a hint to add a `use`.

The **orphan rule**: you may implement a trait for a type only if the trait or the type belongs to your crate
(E0117). Two implementations for the same type overlap and are rejected (E0119).

## Generics and bounds

```rust
fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> { /* ... */ }
fn report<T>(value: T) where T: std::fmt::Display { println!("{value}"); }
```

Inside a generic function you may only do what the bounds promise. Comparing two `T` without `PartialOrd` is E0369;
calling `largest` with a type that does not meet the bound is E0277 (the trait bound is not satisfied).

A trait can have an **associated type**, such as `Iterator::Item`: one choice per implementation. A generic
parameter (`From<T>`) lets one type implement the trait many times.

## Static and dynamic dispatch

Generics (and `impl Trait` in a parameter) use **static dispatch**: the compiler generates a separate copy for each
concrete type (monomorphization). Calls are direct and can be inlined; the program may grow.

`dyn Trait` uses **dynamic dispatch**: a `&dyn Trait` or `Box<dyn Trait>` is a pointer to the value plus a pointer to
a table of its methods. One copy of the code, and a `Vec<Box<dyn Trait>>` can hold different types at once.

Not every trait works as `dyn`. It must be *dyn compatible* (formerly "object safe"): for example, no generic
methods, no method that returns `Self`, and no `Sized` supertrait. Breaking this gives E0038. A method that needs
`where Self: Sized` is left out of the table and stays allowed.

Choose generics when the set of types is known at compile time and speed matters; choose `dyn` for a mixed
collection, plug-ins, or to keep compile time and binary size down.

[Static and dynamic dispatch](pictures.yaml#dispatch)

> A wall socket does not care whether you plug in a kettle, a lamp or a charger: it only asks that the plug match the
> standard shape. That shape is a trait. A cable wired straight to one fixed appliance is like a generic (`T: Trait`),
> while a multi-socket strip holding a lamp and a charger side by side is like `Vec<Box<dyn Trait>>`. Where the
> picture breaks: you can jam a bad adapter into a real socket and trip the breaker, while Rust checks every trait
> bound before the program runs.

## `Sized`

A type is `Sized` when its size is known at compile time. Every generic parameter has an implicit `T: Sized` bound.
`str`, `[T]` and `dyn Trait` are not sized, so you use them behind a pointer. Write `T: ?Sized` to accept them:

```rust
fn size<T: ?Sized>(value: &T) -> usize { size_of_val(value) }
```

## `Send` and `Sync`

Two marker traits say what is safe with threads. `T: Send` means a value may move to another thread. `T: Sync` means
several threads may use `&T`; that is the same as `&T: Send`. The compiler implements them automatically when all
fields are `Send` or `Sync`.

`Rc<T>` is neither, because its counter is not atomic. `Cell<T>` is `Send` (for a `Send` `T`) but not `Sync`. When
you spawn a thread with a value that is not `Send`, the compiler refuses the program. A **data race** is two threads using the same data at once while at least one writes. Data races are therefore
compile errors, not bugs that appear sometimes.

## `PhantomData`

A type parameter that no field uses is an error (E0392). `PhantomData<T>` is a field of size zero that says "this type
is about `T`". It lets `Id<User>` and `Id<Order>` be different types although both hold only a `u32`.

## Standard traits

Derive what you need: `#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]`.

- `Debug` is `{:?}` for programmers. `Display` is `{}` for people; you write it by hand.
- `PartialEq` and `PartialOrd` may have values that compare as unequal to everything: `f64::NAN`. So `f64` has no
  `Eq` or `Ord`, and cannot be a `HashMap` key.
- `Hash` must agree with `Eq`: equal values give equal hashes.
- A derived `Ord` compares fields in the order they are written; an enum compares variants in the order they are
  declared (or by their numbers, if you assign them).
- `Default` gives a starting value; `Drop` runs code when a value is destroyed; `Iterator` needs only `next` and
  gives dozens of adapters such as `map`, `filter` and `sum`.

`Display` for a time of day, with two digits for the minutes (`{:02}`):

```rust
impl std::fmt::Display for Clock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{:02}", self.hours, self.minutes) // 7:05
    }
}
```

## Operator traits

Operators are traits in `std::ops`: `Add` for `+`, `Sub`, `Mul`, `Neg`, `AddAssign` for `+=`, `Index` for `[]`.
`==` is `PartialEq` and `<` is `PartialOrd`.

```rust
impl std::ops::Add for Meters {
    type Output = Meters;
    fn add(self, other: Meters) -> Meters { Meters(self.0 + other.0) }
}
```

`add` takes `self` by value. For types that are not `Copy`, implement it for references too if you need to keep the
operands.

## Exercises

Solve the six tasks in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Then run:

```bash
cargo test -p traits -- --ignored
```
