# Ownership and memory

> **You need first:** [Basics](../basics/en.md).

How Rust frees memory without a garbage collector, and why the compiler refuses some programs that look fine. The
examples are in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p ownership
cargo test -p ownership
```

## The three rules

1. Every value has one owner: a variable, a field, an element of a collection.
2. When the owner goes out of scope, the value is dropped and its memory is freed.
3. Ownership can move to a new owner; the old one cannot be used after that.

Values with a fixed size can live on the stack. A `String` or a `Vec` keeps a small header (pointer, length,
capacity) with the owner and its contents on the heap. Dropping the owner frees the contents too.

## Moves, `Copy` and `Clone`

```rust
let a = String::from("hi");
let b = a;              // moved: only the header is copied, the text stays where it is
// println!("{a}");     // error E0382: borrow of moved value
println!("{b}");
```

A type that is `Copy` (numbers, `bool`, `char`, shared references, tuples and arrays of `Copy` types) is duplicated
bit by bit instead, so the old name stays usable. Your own type can derive `Clone, Copy` when all its fields are
`Copy`. A type that has its own `Drop` code cannot be `Copy`.

`clone()` is an explicit, possibly expensive duplicate, for example a new heap buffer for a `String`. Reach for it
when you really need two independent values, not only to silence the compiler.

## Borrowing

A reference uses a value without owning it.

- `&T` is a shared reference: read, and there may be many at once.
- `&mut T` is an exclusive reference: read and write, and no other reference to the same data may be in use.

```rust
let mut list = vec![1, 2, 3];
let first = &list[0];
// list.push(4);        // error E0502: the push needs `&mut list` while `first` is alive
println!("{first}");
list.push(4);           // fine: `first` is not used any more
```

The rule is not pedantry: `push` may move the elements to a bigger buffer, and `first` would point to freed memory.
A borrow ends at its last use, not at the end of the block. Other errors of this family are E0499 (two `&mut` at
once), E0505 (moving a value that is borrowed), E0507 (moving out of a reference) and E0596 (`&mut` of a binding
without `mut`).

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

## Slices

`&[T]` is a pointer and a length: a view into an array or a `Vec`. `&str` is the same for UTF-8 text. Take slices
as parameters (`&str` instead of `&String`, `&[T]` instead of `&Vec<T>`): the function then works with more
callers. Text is sliced by byte positions, and `&word[0..1]` panics when position 1 is inside a letter.

## `Box`, `Rc` and `Arc`

- `Box<T>` is a single owner of a value on the heap. You need it for recursive types (E0072: the type would have
  infinite size), for `Box<dyn Trait>`, and to move a large value cheaply.
- `Rc<T>` is shared ownership in one thread. `Rc::clone` only adds to a counter; the value is dropped when the
  last owner is gone.
- `Arc<T>` does the same with an atomic counter, so threads may share it. `Rc` cannot be sent to another thread:
  the compiler says `Rc<..>` cannot be sent between threads safely (E0277).

`Rc` and `Arc` give only shared access. Two values that own each other through `Rc` are never freed; `Weak` breaks
such a cycle.

## Interior mutability: `Cell` and `RefCell`

Sometimes a value must change behind a `&T`, for example a cache or a counter.

- `Cell<T>` replaces the whole value (`set`, `replace`, and `get` for `Copy` types). It never hands out a
  reference to the inside, so it cannot fail.
- `RefCell<T>` hands out references (`borrow`, `borrow_mut`) and checks the borrow rules while the program runs.
  Breaking them panics; `try_borrow_mut` returns an error instead.

`Rc<RefCell<T>>` is "several owners that may change it". Neither cell can be shared between threads; there you use
a lock such as `Mutex`, or an atomic.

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

Solve the seven tasks in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Then run:

```bash
cargo test -p ownership -- --ignored
```
