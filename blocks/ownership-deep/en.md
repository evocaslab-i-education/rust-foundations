# Ownership, deeper

> **You need first:** [Ownership and memory](../ownership/en.md).

Lifetimes, smart pointers, interior mutability, `Cow`, conversions and `Pin`. You need this block before "Traits and
types"; in the standard course it comes after "A first web service". The examples are in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p ownership-deep
cargo test -p ownership-deep
```

Two things are used below before you meet them in full. `impl Type { ... }` gives a type its own functions, called
**methods**: in `fn value(&self)`, `self` is the value the method is called on (`x.value()`), and `Self` means the type
itself. `struct Percent(u8);` is a struct with one unnamed field, read as `self.0`. A **trait** is a set of methods
that a type promises to have; `impl TheTrait for Type` keeps the promise, and `dyn TheTrait` means "some type that
keeps it". The next block explains traits; here copy their shape.

## Lifetimes

A lifetime is the part of the program where a reference is valid. The compiler must know that no reference outlives
its value.

```rust
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if right.len() > left.len() { right } else { left }
}
```

`'a` does not make anything live longer. It states a relation: the result is valid only while both inputs are.
Without it you get E0106 (missing lifetime specifier). Often you write nothing, because of the elision rules: with
one input reference the output borrows from it, and in a method with `&self` the output borrows from `self`.

Returning a reference to a local value is E0515; return the owned value instead. A struct that holds a reference
needs a lifetime parameter: `struct Excerpt<'a> { part: &'a str }`. When a borrowed value dies too early you see
E0597. `'static` means "valid for the whole program", as string literals are.

## `Box`, `Rc` and `Arc`

- `Box<T>` is a single owner of a value on the heap. You need it for recursive types (E0072: the type would have
  infinite size), for `Box<dyn Trait>`, and to move a large value cheaply.
- `Rc<T>` is shared ownership in one thread. `Rc::clone` only adds to a counter; the value is dropped when the
  last owner is gone.
- `Arc<T>` does the same with an atomic counter, so threads may share it. (A *thread* is a line of work that runs at
  the same time as others; an *atomic* counter is one that several threads can change safely.) `Rc` cannot be sent to another thread:
  the compiler says `Rc<..>` cannot be sent between threads safely (E0277).

`Rc` and `Arc` give only shared access. Two values that own each other through `Rc` are never freed; `Weak` breaks
such a cycle.

> In a shared office, several people hold a key: nobody turns off the lights while anyone else is still inside, and
> the last person out switches them off — that is how `Rc` and `Arc` count owners. A visitor pass valid only while the
> host is in the building is like a lifetime `'a`: it does not keep the host in the building longer, it only states
> that the pass stops being valid once the host leaves. Where the picture breaks: a person can forget the light
> switch, while Rust counts owners automatically and checks lifetimes at compile time.

## Interior mutability: `Cell` and `RefCell`

Sometimes a value must change behind a `&T`, for example a cache or a counter.

- `Cell<T>` replaces the whole value (`set`, `replace`, and `get` for `Copy` types). It never hands out a
  reference to the inside, so it cannot fail.
- `RefCell<T>` hands out references (`borrow`, `borrow_mut`) and checks the borrow rules while the program runs.
  Breaking them panics; `try_borrow_mut` returns an error instead.

`Rc<RefCell<T>>` is "several owners that may change it". Neither cell can be shared between threads; there you use
a lock such as `Mutex`, or an atomic.

[How to choose a wrapper for a heap value](pictures.yaml#smart-pointers)

## `Cow`: copy on write

`Cow<'a, str>` is either `Borrowed(&'a str)` or `Owned(String)`. A function that usually returns its input unchanged
can borrow, and allocate only when it has to change something. Both variants read like a `&str`; `into_owned()`
gives a `String`.

## Conversions

- `From<T>` is a conversion that always works. Implementing it gives `Into` for free: `let text: String = "a".into();`
- `TryFrom<T>` can fail and returns a `Result`; it gives `TryInto`. Prefer it to `as`, which silently cuts numbers:
  `256_i64 as u8` is 0.
- `AsRef<T>` is a cheap view as another type: `fn open(path: impl AsRef<Path>)` accepts `&str`, `String` and
  `PathBuf`.

## A word about `Pin`

Every Rust value can normally be moved in memory. A value that holds a pointer into itself would break if moved;
the futures made by `async fn` can be like that. `Pin<P>` wraps a pointer (`Box`, `&mut`) and promises that the
value behind it will not be moved again. Types that do not care implement `Unpin`. You meet `Pin` when you write
or drive futures by hand; in ordinary code you can leave it alone.

## Exercises

Solve the five tasks in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Then run:

```bash
cargo test -p ownership-deep -- --ignored
```

Stuck? There are [hints](hints.en.md). Then: [self-check](self-check.en.md).
