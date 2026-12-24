# Self-check: ownership and memory

Answer in your own words before you open an answer.

## Why does the last line not compile?

```rust
let a = String::from("hi");
let b = a;
println!("{a}");
```

### Answer

`String` is not `Copy`, so `let b = a` moves the value: `b` is the owner now, and `a` cannot be used (E0382). Print `b`,
borrow with `let b = &a`, or clone when you need two independent texts.

## `let b = a` works for `i32` and both names stay usable. What is the difference?

### Answer

`i32` is `Copy`: the bits are duplicated and nothing on the heap has an owner to pass on. A `String` owns memory on the
heap; two owners would free it twice.

## When does a borrow end: at the closing brace or earlier?

### Answer

At its last use. That is why you can push to a vector after the last line that uses a reference to one of its elements.

## What does `'a` in `fn longest<'a>(left: &'a str, right: &'a str) -> &'a str` promise?

### Answer

That the result is valid only while both inputs are. It describes a relation between references; it does not make any
value live longer.

## You need a list with two owners in one thread. And with owners in several threads?

### Answer

`Rc<Vec<T>>` in one thread. `Arc<Vec<T>>` for several: its counter is atomic. Both give only shared access to the list.

## Two `borrow_mut()` of one `RefCell` are alive at the same time. What happens, and when?

### Answer

The program compiles and panics while it runs: `RefCell` checks the borrow rules at run time. `try_borrow_mut` returns
an error instead of the panic.

## Why does a function that usually changes nothing return `Cow<str>` and not `String`?

### Answer

It can return `Cow::Borrowed` with the input and allocate nothing. It allocates a `String` for `Cow::Owned` only when it
has something to change.
