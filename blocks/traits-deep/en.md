# Traits, deeper

> **You need first:** [Traits and types](../traits/en.md).

You can write a trait, a generic function and a `dyn` list. This block is for the day when the compiler refuses one of
them, or when you want `+`, `sort` and `HashSet` to understand a type of your own. It is a reference: read the section
you need, or all of them in order.

**New here:** operators as traits, associated types, the orphan rule, `Ord` and `Hash` by hand, dyn compatibility,
`?Sized`, `PhantomData`, `Send` and `Sync`.

The examples are in [`code/src/main.rs`](code/src/main.rs), and you can run them:

```bash
cargo run -p traits-deep
```

## 1. Operators are traits

`a + b` calls a method of the trait `Add`, and `*` one of `Mul`; both are in `std::ops`. Write the trait for your type,
and the operator works:

```rust
struct Meters(u32);
struct SquareMeters(u32);

impl Mul for Meters {
    type Output = SquareMeters;

    fn mul(self, other: Meters) -> SquareMeters {
        SquareMeters(self.0 * other.0)
    }
}
```

`type Output` is an **associated type**: a type that each implementation picks for itself. Metres times metres give
square metres, and adding a length to an area does not compile at all.

The value on the left decides whose implementation is used. After `impl Mul<i32> for Vector` you can write
`vector * 3`, but `3 * vector` is a different one: `impl Mul<Vector> for i32`. The type in the angle brackets is the
right-hand side.

> **Which to choose for your own trait.** An associated type gives **one** answer per type: an iterator of lines gives
> lines. A parameter, as in `From<T>`, allows many: a type can be made from a `u8` and also from a `char`.

## 2. Whose trait, whose type: the orphan rule

You want `println!("{route}")` for a `Vec<String>` with city names, and write `impl fmt::Display for Vec<String>`:

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
```

The trait or the type has to be yours. Otherwise two libraries could give `Vec<String>` two different `Display`s, and
your program would not know which one is meant. The way out is a type of your own around the foreign one, a **newtype**:

```rust
struct Route(Vec<String>);

impl Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.join(" -> "))
    }
}
```

The box costs nothing while the program runs: a `Route` takes as much memory as its `Vec`.

## 3. Order and equality of your own

`sort` needs the trait `Ord`. `#[derive(PartialEq, Eq, PartialOrd, Ord)]` writes it for you and compares the fields **in
the order they are written** in the struct. For a train with the fields `number` and `minute` that sorts by number,
although a timetable goes by time. Then write `cmp` by hand:

```rust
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
```

`cmp` answers with `Less`, `Equal` or `Greater`. `then_with` asks the second question only when the first answer was
`Equal`. To reverse the order, compare the two the other way round: `other.minute.cmp(&self.minute)`.

**Why are there two traits, `PartialOrd` and `Ord`?** Because of the "not a number" value of floats:
`f64::NAN == f64::NAN` is `false`. A type with such a value has no full equality (`Eq`) and no full order (`Ord`), so
`sort()` refuses a `Vec<f64>`:

```text
error[E0277]: the trait bound `{float}: Ord` is not satisfied
```

Say which order you want: `values.sort_by(f64::total_cmp)`. For the same reason an `f64` cannot be a key of a
`HashMap`.

**`Hash` must agree with `==`.** A `HashSet` first looks at the hash, a number made from the value, and compares with
`==` only the values with an equal hash. So equal values must give equal hashes. If car plates `AA 1234` and `AA1234`
are equal for you, the hash has to ignore the space too:

```rust
impl Hash for Plate {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.letters().hash(state);
    }
}
```

`letters()` is the plate without spaces, and `==` compares the same text. The compiler cannot check this agreement:
break it, and the set will hold "the same" plate twice.

## 4. When a trait does not work as `dyn`

Add a method that returns `Self` to a trait of shapes, and an old `Box<dyn Shape>` stops compiling:

```text
error[E0038]: the trait `Shape` is not dyn compatible
```

A `dyn` value carries a table with one address for each method. A method that returns `Self` does not fit there: the
caller does not know which type, and so how many bytes, it will get. A generic method, `fn save<W: Write>(...)`, does
not fit either: it is not one function but a new one for each `W`. (Older texts call such a trait "not object safe".)

If you need the method only where the exact type is known, leave it out of the table:

```rust
trait Shape {
    fn area(&self) -> u32;

    fn scaled(&self, times: u32) -> Self
    where
        Self: Sized;
}
```

`Square(2).scaled(2)` works, `Box<dyn Shape>` works again, and `scaled` cannot be called through it.

> A restaurant menu lists each dish with one number, and any waiter can serve by it. "The chef cooks whatever you
> describe" cannot get a number on the menu: it is not one dish. That is a generic method. The kitchen can still do it
> for guests who come to the counter, which is `where Self: Sized`. Where the picture breaks: a waiter can go and ask
> the chef, while a `dyn` call knows only the table.

## 5. `Sized` and `?Sized`

`str`, `[u8]` and `dyn Display` have no size known in advance, so you meet them only behind a pointer: `&str`,
`Box<dyn Display>`. A type parameter silently requires a known size, and therefore this function does not take `"tea"`:

```rust
fn boxed_text<T: Display>(value: &T) -> String {
    format!("[{value}]")
}
```

```text
error[E0277]: the size for values of type `str` cannot be known at compilation time
```

`"tea"` is a `&str`, so `T` would be `str`. The function only borrows the value and does not need its size, so lift the
requirement: `<T: Display + ?Sized>`. Read it as "maybe without a known size".

## 6. A type only for the compiler: `PhantomData`

The ids of a user and of an order are both numbers, and mixing them up is an expensive mistake. Write one type `Id<T>`,
where `T` says whose id it is. But no field holds a `T`, and the compiler refuses:

```text
error[E0392]: type parameter `T` is never used
```

`PhantomData<T>` is a field of size zero that uses `T`:

```rust
struct Id<T> {
    number: u32,
    kind: PhantomData<T>,
}
```

Now `greet(user: &Id<User>)` does not accept an `Id<Order>` (E0308), and an `Id<User>` still takes four bytes.

## 7. `Send` and `Sync`

These two traits have no methods. They mark what is safe with threads:

- `T: Send`: a value may **move** to another thread.
- `T: Sync`: several threads may **look at** one value at the same time through `&T`.

Nobody writes them by hand: a type has them when all its fields do. Almost every type is both. The best known exception
is `Rc`, a pointer that counts its owners with an ordinary number; two threads could spoil the count.

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
```

For threads take `Arc`, which counts safely. How threads work is the subject of the block "Concurrency".

## 8. Your turn

Six tasks: vectors, tasks to do, labels and login names, in [`code/src/lib.rs`](code/src/lib.rs):

```bash
cargo test -p traits-deep -- --ignored
```

Stuck? There are [hints](hints.en.md); open one at a time.
