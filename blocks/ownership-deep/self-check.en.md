# Self-check: ownership, deeper

Answer in your own words before you open an answer.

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

## You change a price that two flats hold through `Rc<Cell<u32>>`. What would be different with a `u32` in each flat?

### Answer

Each flat would have a copy of its own, and you would have to change every one. The `Rc` counter does not copy the price; it only
knows how many owners there are.
