# Idioms and type safety

> **You need first:** [Iterators and closures](../iterators/en.md).

Patterns that make wrong programs fail to compile, and habits that Rust programmers expect to see. The examples are
in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p idioms
cargo test -p idioms
```

## Newtypes

A tuple struct with one field is a new type with no run-time cost.

```rust
struct UserId(u64);
struct OrderId(u64);
fn cancel(user: UserId, order: OrderId) { /* ... */ }
// cancel(order, user);   // error E0308: arguments to this function are incorrect
```

Keep the field private and offer a constructor that checks the value (`Email::parse`): every `Email` in the program
is then valid, and no function has to check it again. The idea is often called "parse, don't validate". A newtype
also lets you give somebody else's type a trait from the standard library: `impl Display for Vec<String>` is refused,
because neither the trait nor the type is yours, while your own type around the `Vec` may have it.

## Typestate

Make the state of a value part of its type, and offer each operation only in the states where it makes sense.

`PhantomData<State>` below is a field of size zero. It is there only because every type parameter must be used
somewhere.

```rust
struct Draft;
struct Published;
struct Post<State> { body: String, state: PhantomData<State> }

impl Post<Draft> {
    fn publish(self) -> Post<Published> { /* ... */ }
}
```

Because `publish` takes `self`, the draft is gone afterwards: you cannot edit it after publishing (E0382). Calling a
method that does not exist in the current state is E0599. Use it for protocols with a few fixed steps; if the state
is only known while the program runs, an `enum` is simpler.

> Salt and sugar in plain bowls are easy to mix up, just like two bare `u64` numbers for a user and an order. Labelled
> jars are newtypes (`UserId`, `OrderId`): salt no longer ends up in your tea. And a letter once sealed and dropped in
> the postbox is like typestate (`Post<Draft>` -> `Post<Published>`): once sent, editing a sentence inside is no
> longer an option. Where the picture breaks: in a kitchen you can still pour salt into the sugar jar, while a private
> field inside a newtype only allows values that passed its constructor.

## Builder

When a value has many optional settings, a builder reads better than a long argument list.

```rust
let request = RequestBuilder::new(url).header("Accept", "text/plain").retries(0).build();
```

Each method takes `mut self` and returns `Self`, so calls chain. `build` checks the whole thing once and returns an
`Option` or a `Result` if it can fail. Mark the methods `#[must_use]`: a builder that is dropped did nothing. If all
fields are required, a plain struct literal is better.

## `mem::take` and `mem::replace`

You cannot move a field out of `&mut self` and leave a hole (E0507).

```rust
let lines = std::mem::take(&mut self.lines);              // leaves Vec::new()
let old = std::mem::replace(&mut self.state, State::Done); // leaves the value you give
let value = self.slot.take();                             // Option::take leaves None
```

`take` needs `Default`; `replace` works for any type. This is the usual way to change an `enum` that owns data
without cloning it.

## `impl Trait`

In a parameter, `fn run(items: impl IntoIterator<Item = u32>)` is a generic function with an unnamed type: static
dispatch, and each call may use another type. The caller cannot name that type with `::<...>`.

In a return position, `fn evens() -> impl Iterator<Item = u32>` means "one concrete type that I will not name". Two
branches that return different iterators are E0308; then box them as `Box<dyn Iterator<Item = u32>>`. In edition 2024
the hidden type captures every generic parameter in scope, elided lifetimes included, so it may keep a reference
argument borrowed. `+ use<'a, T>` lists what it captures and can leave lifetimes out (type parameters must stay).

## Generic in, concrete out

Accept the widest thing you can use (`&str`, `impl AsRef<Path>`, `impl IntoIterator`) and return a specific type
(`String`, `Vec<T>`). Callers pass what they have, and the result is easy to use. Do not make every function
generic: it costs compile time and gives longer error messages.

## Exhaustiveness and `#[non_exhaustive]`

`match` must cover every value (E0004 otherwise). In your own code, prefer listing the variants over `_`: when you
add one, the compiler shows every place that has to change.

A library that will add variants or fields later marks the type `#[non_exhaustive]`. Code in **other** crates must
then use a `_` arm, cannot build the struct with a literal (E0639), and needs `..` in struct patterns. Inside the
defining crate the attribute changes nothing.

## Sealed traits

A public trait that other crates may use but not implement:

```rust
mod private { pub trait Sealed {} }
pub trait Unit: private::Sealed { const METERS: f64; }
```

Outside the module `private::Sealed` cannot be named, so nobody else can implement `Unit` (E0277). You may then add
methods to the trait without breaking other people's code.

## Errors you will meet, and what they mean

- E0423, "cannot initialize a tuple struct which contains private fields": someone outside the module tried
  `Email(text)` after `use`. (Written as `module::Email(text)`, it is E0603, "tuple struct constructor is private".)
  That is the point of the private field; call the constructor.
- E0599, "no method named ... found for struct `Post<Published>`": the operation does not exist in this state.
  Check which state the value is in, or whether the method belongs there.
- E0382, "use of moved value": a typestate or builder method took `self`. Keep the returned value:
  `let draft = draft.add_line("x");`.
- E0507, "cannot move out of ... behind a mutable reference": use `mem::take`, `mem::replace` or `Option::take`.

## When not to use them

Each pattern costs some code. A newtype around every number, or a typestate for a flag that changes at run time,
makes a program harder to read. Add the type when a mix-up is plausible and expensive: identifiers, units, checked
input, ordered steps of a protocol.

## Exercises

Solve the seven tasks in [`code/src/lib.rs`](code/src/lib.rs): replace each `todo!()`. Then run:

```bash
cargo test -p idioms -- --ignored
```
