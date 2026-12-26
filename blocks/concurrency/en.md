# Concurrency and async

> **You need first:** [Iterators and closures](../iterators/en.md), [Ownership, deeper](../ownership-deep/en.md).

Concurrency means several pieces of work in progress at once. Rust offers two tools: operating system threads and
`async` tasks. In a **data race** two threads use the same data at once and at least one of them writes; the
result depends on luck. The ownership rules you know turn it into a compile error in safe code. Deadlocks and wrong
logic are still possible. The examples are in [`code/src/main.rs`](code/src/main.rs).

```bash
cargo run -p concurrency
cargo test -p concurrency
```

## Threads

```rust
let handle = std::thread::spawn(move || values.iter().sum::<u64>());
let total = handle.join(); // Err only if the thread panicked
```

A spawned thread may outlive the function that started it, so it cannot borrow local variables: `move` gives it
ownership. A scope waits for its threads before it returns, so inside it you may borrow:

```rust
std::thread::scope(|scope| {
    let longest = scope.spawn(|| words.iter().map(|w| w.len()).max());
    longest.join()
});
```

A program ends when `main` returns, even if other threads are still running. Join the threads whose work matters.

## Channels

`std::sync::mpsc` means many producers, one consumer. Clone the sender for each producer. The receiver's loop ends
when **every** sender is dropped. A classic hang is keeping the original sender alive while waiting for the end.
`channel()` never blocks the sender; `sync_channel(n)` blocks it when `n` messages wait, which limits memory.

## Shared state

`Send` marks types that may move to another thread, `Sync` types that may be shared between threads. `Rc` is
neither, `Arc` (atomically reference counted) is for sharing across threads.

```rust
let total = Arc::new(Mutex::new(0));
let for_thread = Arc::clone(&total);
thread::spawn(move || *for_thread.lock().unwrap() += 1);
```

- `lock()` returns a guard; the lock is released when the guard is dropped. Keep it for a short time.
- `lock()` returns an error if a thread panicked while holding the lock ("poisoning").
- `RwLock` allows many readers or one writer. It helps when reads dominate.
- Atomics such as `AtomicU64` need no lock for a single number. `Ordering::Relaxed` is enough for a counter that
  nothing else depends on; if other data is published together with it, you need a stronger ordering such as
  `Release`/`Acquire`. When unsure, use a `Mutex`.
- Deadlock: two threads each hold one lock and wait for the other. Take locks in one order everywhere.

## Async and tokio

An `async fn` returns a **future**: a value that does nothing until it is awaited. A runtime (here
[tokio](https://tokio.rs)) drives futures. At `.await` a future may pause and let the thread run another one. That
is cheap: a server can wait on thousands of connections with a few threads. It does not make CPU work faster.

```rust
#[tokio::main]
async fn main() {
    let answer = job().await;
}
```

`job(1).await; job(2).await;` runs one after the other. To run at the same time, use `tokio::join!` for a fixed
number, or spawn tasks:

```rust
let mut set = JoinSet::new();
set.spawn(job(1));
set.spawn(job(2));
while let Some(result) = set.join_next().await { /* in finishing order */ }
```

A spawned task runs even if you never await its handle. It must own what it uses (`'static`) and be `Send` on the
multi-thread runtime.

## `select!`, timeouts and cancellation

`tokio::select!` waits for the first of several futures and **drops the others**. Dropping a future cancels it: it
simply never continues past its current `.await`. `tokio::time::timeout(limit, future)` does this with a clock.

So ask: what is lost if this future stops at this `.await`? A *cancel safe* operation loses nothing
(`mpsc::Receiver::recv` is one). Others, such as reading an exact number of bytes, can lose data that was already
read. The tokio documentation says which is which.

For a task that needs to stop cleanly, pass it a `CancellationToken` (from `tokio-util`) and let it check
`token.cancelled()` in a `select!`. `JoinHandle::abort` stops a task at its next `.await` without asking.
Dropping a `JoinHandle` does **not** stop the task; dropping a `JoinSet` does abort its tasks.

[What happens to the other future when one arm of `select!` finishes first](pictures.yaml#select-cancel)

## Blocking pitfalls

- A blocking call (`std::thread::sleep`, a long computation, blocking file or network I/O) inside a task holds a
  runtime thread, and other tasks wait. Use `tokio::time::sleep`, async I/O, or
  `tokio::task::spawn_blocking`.
- `spawn_blocking` work cannot be cancelled once it runs.
- Do not hold a `std::sync::Mutex` guard across `.await`: the other side may need the same thread to release it.
  Lock, copy what you need, drop the guard, then await. `tokio::sync::Mutex` exists for the rare case where you must
  keep a lock across an await.
- A test with `#[tokio::test(start_paused = true)]` uses a virtual clock, so timing tests are fast and exact (needs
  tokio's `test-util` feature).

> One cook puts the kettle on, chops vegetables while it heats, and comes back when it whistles: that is async and
> .await (you do not chop faster, you just stop wasting time waiting; staring at the kettle freezes every other dish,
> just like a blocking call inside an async task). Two cooks chopping two dishes at the same time are threads, passing
> bowls across on a tray is a channel, and a single cutting board that only one cook can use at a time is a Mutex.
> Where the picture breaks: you can tap a real cook on the shoulder mid-chop, while a runtime cannot pause a blocking
> call inside a task until control reaches an .await.

## Exercises

Solve the seven exercises in [`code/src/lib.rs`](code/src/lib.rs): a parallel sum, ordered results through a
channel, a shared counter (two methods), concurrent jobs, a deadline and a cancellable collector. Then run:

```bash
cargo test -p concurrency -- --ignored
```
