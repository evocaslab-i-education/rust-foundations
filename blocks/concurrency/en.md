# Concurrency and async

> **You need first:** [Iterators and closures](../iterators/en.md), [A first web service](../web-first/en.md).

Meterbook asks a person to type in each value. Some meters can answer by radio, but slowly, and one with an empty battery
never answers at all. If a program asks them one after the other, it mostly stands and waits.

**In short:** threads and tasks let you wait for many things at the same time. The compiler refuses programs in which two of
them could spoil each other's data. Every wait gets a limit, and every background job gets a way to stop.

**New here:** threads, channels, `Mutex` for threads, tasks and `JoinSet`, a time limit, `select!`, a clean stop. In your
first web service `async` and `Arc<Mutex<...>>` were recipes; now you learn what is behind them.

## 1. Run it

```bash
cargo run -p concurrency -- one-by-one
cargo run -p concurrency -- threads
```

```text
kitchen: 1204
bath: 87
garage: 540
cellar: 2310
1000 ms
```

```text
bath: 87
garage: 540
kitchen: 1204
cellar: 2310
at most 4 at once
400 ms
```

The same answers in less time and in another order. (Your times may differ by a few milliseconds.)

## 2. Predict

The four meters need 300, 100, 200 and 400 milliseconds. `tasks` also asks a fifth one, in the garden, whose battery is empty.
For each meter the program waits at most 500 milliseconds. `district` asks a thousand meters that need 200 milliseconds each.
How long does each command take?

```bash
cargo run -p concurrency -- tasks
cargo run -p concurrency -- district
```

<details>
<summary>The answers</summary>

About 500 and about 250 milliseconds. In `tasks` everything is as slow as the slowest: the limit for the garden. The
thousand meters take hardly longer than one, because they all wait at the same time.

</details>

## 3. Build

A new, small program, so that nothing distracts you: `cargo new ask-meters`.

### Step 1: slow meters

The file `src/meters.rs` stands for the radio. It pretends: instead of asking a device, it waits.

```rust
//! Meters that answer slowly, or never.

use std::thread;
use std::time::Duration;

/// A meter in the house, asked by radio.
#[derive(Clone)]
pub struct Meter {
    pub name: String,
    pub value: u32,
    /// How long the answer takes.
    pub delay: Duration,
}

/// The four meters of a house: together they need a second.
pub fn house() -> Vec<Meter> {
    [
        ("kitchen", 1204, 300),
        ("bath", 87, 100),
        ("garage", 540, 200),
        ("cellar", 2310, 400),
    ]
    .map(|(name, value, millis)| Meter {
        name: name.to_string(),
        value,
        delay: Duration::from_millis(millis),
    })
    .to_vec()
}

/// Ask a meter and wait for the answer. The thread can do nothing else meanwhile.
pub fn ask(meter: &Meter) -> u32 {
    thread::sleep(meter.delay);
    meter.value
}
```

In `src/main.rs` first the simple way:

```rust
mod meters;

use std::env;
use std::process::ExitCode;
use std::time::Instant;

use meters::{Meter, ask, house};

/// One after the other: the times add up.
fn one_by_one(meters: &[Meter]) -> Vec<(String, u32)> {
    meters
        .iter()
        .map(|meter| (meter.name.clone(), ask(meter)))
        .collect()
}
```

```rust
fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_default();
    let start = Instant::now();
    match command.as_str() {
        "one-by-one" => {
            for (name, value) in one_by_one(&house()) {
                println!("{name}: {value}");
            }
        }
        _ => {
            eprintln!("error: usage: one-by-one | threads | tasks | district | watch");
            return ExitCode::from(2);
        }
    }
    println!("{} ms", start.elapsed().as_millis());
    ExitCode::SUCCESS
}
```

`cargo run -- one-by-one` needs a second: 300 + 100 + 200 + 400.

### Step 2: a thread for each meter

A **thread** is a line of work of its own. Each one goes through its code from top to bottom, and the operating system runs
many of them at the same time.

```rust
/// One thread for each meter. The answers come in the order in which they are ready.
fn with_threads(meters: &[Meter]) -> Vec<(String, u32)> {
    let (sender, receiver) = mpsc::channel();
    let mut answers = Vec::new();
    thread::scope(|scope| {
        for meter in meters {
            let sender = sender.clone();
            scope.spawn(move || {
                let value = ask(meter);
                let _ = sender.send((meter.name.clone(), value));
            });
        }
        drop(sender);
        for answer in receiver {
            answers.push(answer);
        }
    });
    answers
}
```

Above it add `use std::sync::mpsc;` and `use std::thread;`, and in `main` an arm `"threads"` like the first one.

- `scope.spawn(closure)` starts a thread. **The scope ends only when all its threads have ended.** That is why they may borrow
  `meters`: it cannot disappear while they run.
- A **channel** carries values from one thread to another. `mpsc` stands for many senders, one receiver, so each thread gets a
  clone of the sender.
- `for answer in receiver` waits for the next answer and ends when **no sender is left**. The threads drop theirs when they are
  done; the first one you drop yourself, with `drop(sender)`.
- `send` fails only if nobody receives any more. Here that cannot happen, so `let _ =` drops the result.

If a thread has just one result, you need no channel: `spawn` returns a handle, and `handle.join()` waits and gives you what
the closure returned, or an `Err` if the thread panicked.

`thread::spawn` without a scope also exists. Such a thread may live longer than the function that started it, so it may borrow
nothing: it takes everything with `move`. Values with several owners are then wrapped in `Arc`, which counts its owners and
frees the value after the last one.

### Step 3: one value for all threads

How many meters are being asked at the same moment? All threads have to change one counter.
The line with `mpsc` becomes `use std::sync::{Mutex, PoisonError, mpsc};`.

```rust
/// How many meters are being asked now, and the most there ever were.
#[derive(Default)]
struct Busy {
    now: u32,
    most: u32,
}
```

```rust
/// Lock, change, unlock: the guard goes away at the end of this function.
fn change(busy: &Mutex<Busy>, how: impl FnOnce(&mut Busy)) {
    let mut guard = busy.lock().unwrap_or_else(PoisonError::into_inner);
    how(&mut guard);
}
```

`Mutex` holds the value and gives it to **one thread at a time**. `lock()` waits for its turn and returns a *guard*; through
it you reach the value. When the guard goes out of scope, the next one may go in. So keep it for a short time, and never
while you wait for something slow.

`lock()` returns an `Err` if another thread panicked while it held the lock. Our counter is still good then, and
`PoisonError::into_inner` says "give it to me anyway".

```rust
/// One thread for each meter. The answers come in the order in which they are ready.
fn with_threads(meters: &[Meter]) -> (Vec<(String, u32)>, u32) {
    let busy = Mutex::new(Busy::default());
    let (sender, receiver) = mpsc::channel();
    let mut answers = Vec::new();
    thread::scope(|scope| {
        for meter in meters {
            let sender = sender.clone();
            let busy = &busy;
            scope.spawn(move || {
                change(busy, |busy| {
                    busy.now += 1;
                    busy.most = busy.most.max(busy.now);
                });
                let value = ask(meter);
                change(busy, |busy| busy.now -= 1);
                let _ = sender.send((meter.name.clone(), value));
            });
        }
        drop(sender);
        for answer in receiver {
            answers.push(answer);
        }
    });
    let most = busy
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner)
        .most;
    (answers, most)
}
```

`into_inner()` takes the value out when no thread is left. In `main`, print `most`:

```text
at most 4 at once
```

### Step 4: tasks

A thread costs memory and time to start. For a thousand meters which only make us wait, there is something lighter: a **task**.
A few threads share all the tasks, and a task that waits gives its thread away.

```bash
cargo add tokio@1.54.2 --no-default-features --features macros,rt-multi-thread,signal,time
cargo add tokio-util@0.7.20 --no-default-features
```

In `meters.rs`:

```rust
/// A meter with an empty battery.
pub fn silent() -> Meter {
    Meter {
        name: "garden".to_string(),
        value: 0,
        delay: Duration::from_hours(1),
    }
}

/// A whole district: `count` meters that need 200 milliseconds each.
pub fn district(count: u32) -> Vec<Meter> {
    (0..count)
        .map(|number| Meter {
            name: format!("meter {number}"),
            value: number,
            delay: Duration::from_millis(200),
        })
        .collect()
}

/// Ask a meter. While the answer is on its way, the thread is free for other tasks.
pub async fn ask_async(meter: &Meter) -> u32 {
    tokio::time::sleep(meter.delay).await;
    meter.value
}
```

**Calling an `async fn` does nothing yet.** You get a *future*, a piece of work that runs only when somebody waits for it with
`.await`. At each `.await` the task may pause and another one runs on this thread.

In `main.rs`, add `Duration` to the `use` of `std::time`, and `ask_async`, `district`, `silent` to `use meters::{...}`:

```rust
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

/// How long we wait for one meter.
const LIMIT: Duration = Duration::from_millis(500);

/// One task for each meter. `None` is a meter that did not answer within `limit`.
async fn with_tasks(meters: Vec<Meter>, limit: Duration) -> Vec<(String, Option<u32>)> {
    let mut set = JoinSet::new();
    for meter in meters {
        set.spawn(async move {
            let value = timeout(limit, ask_async(&meter)).await.ok();
            (meter.name, value)
        });
    }
    let mut answers = Vec::new();
    while let Some(done) = set.join_next().await {
        match done {
            Ok(answer) => answers.push(answer),
            Err(error) => eprintln!("a task failed: {error}"),
        }
    }
    answers
}
```

- `ask_async(&a).await; ask_async(&b).await;` would again be one after the other. `set.spawn` starts a task that runs beside
  the others. `join_next` gives you the results in the order in which they are ready.
- A spawned task may live longer than the function, so it takes its data with `async move`.
- **`timeout(limit, future)`** waits for the future, but not longer than `limit`. When the time is over, the future is dropped,
  and with that it is cancelled: it never goes on past its `.await`. `.ok()` turns the result into an `Option`.
- `join_next` gives an `Err` when a task panicked. The other tasks go on.

`main` becomes `#[tokio::main] async fn main()`, which starts tokio, the *runtime* that shares out the tasks. The arms:

```rust
        "tasks" => {
            let mut meters = house();
            meters.push(silent());
            for (name, value) in with_tasks(meters, LIMIT).await {
                match value {
                    Some(value) => println!("{name}: {value}"),
                    None => println!("{name}: no answer"),
                }
            }
        }
        "district" => {
            let answers = with_tasks(district(1000), LIMIT).await;
            let silent = answers.iter().filter(|(_, value)| value.is_none()).count();
            println!("{} meters asked, {silent} silent", answers.len());
        }
```

### Step 5: a job that you can stop

A server often has a job in the background. This one asks all meters again and again:

```rust
/// Ask all meters again and again until `stop`. Returns how many rounds were finished.
async fn watch(meters: Vec<Meter>, pause: Duration, stop: CancellationToken) -> u32 {
    let mut rounds = 0;
    loop {
        let answers = with_tasks(meters.clone(), LIMIT).await;
        rounds += 1;
        println!("round {rounds}: {} answers", answers.len());
        tokio::select! {
            () = stop.cancelled() => return rounds,
            () = sleep(pause) => {}
        }
    }
}
```

**`select!` waits for several futures at once.** The first one that is ready wins, and its arm runs. The others are dropped,
so they are cancelled. An arm can also catch a value: `message = receiver.recv() => ...`.

[What happens to the work when the stop signal comes first](pictures.yaml#select-cancel)

Look at **where** we wait for `stop`: only in the pause between two rounds. A round that has begun is always finished. If the
round itself stood in the `select!`, it could be cut in the middle.

```rust
/// Watch the house until Ctrl+C.
async fn watch_until_ctrl_c() {
    let stop = CancellationToken::new();
    let watcher = tokio::spawn(watch(house(), Duration::from_secs(1), stop.clone()));
    if let Err(error) = tokio::signal::ctrl_c().await {
        eprintln!("cannot wait for Ctrl+C: {error}");
    }
    println!("stopping after this round");
    stop.cancel();
    match watcher.await {
        Ok(rounds) => println!("finished: {rounds} rounds, none cut short"),
        Err(error) => eprintln!("the watcher failed: {error}"),
    }
}
```

`CancellationToken` is a flag that its clones share: whoever calls `cancel()` wakes everyone who waits in `cancelled()`. Add
the arm `"watch" => watch_until_ctrl_c().await,` and press Ctrl+C after a few rounds:

```text
round 1: 4 answers
round 2: 4 answers
round 3: 4 answers
stopping after this round
finished: 3 rounds, none cut short
```

Waiting for `watcher` at the end matters: when `main` returns, all tasks simply disappear, finished or not.

> One cook puts the kettle on, cuts vegetables while it heats and comes back when it whistles: those are tasks. The cook does not
> cut any faster, there is just no standing around. Two cooks cutting at the same time are threads. The one good knife, which
> only one of them can hold, is a `Mutex`. Where the picture breaks: you can call to a cook in the middle of the cutting. A task
> that computes and never reaches an `.await` hears nobody.

## 4. Break it

**Forget `drop(sender)`.** The program compiles, asks all meters and then hangs for ever: one sender is still there, so the
`for` loop waits for its message. Stop it with Ctrl+C.

**Count without a `Mutex`.** Put `let mut asked = 0;` before the scope, `let count = &mut asked;` in the `for` loop next to
`let busy = &busy;`, and `*count += 1;` in the thread (a bare `asked += 1;` would copy the number into the `move` closure):

```text
error[E0499]: cannot borrow `asked` as mutable more than once at a time
```

Two threads that change one number at the same moment can lose a change. This is called a **data race**, and it would show itself
only now and then. It is the rule you know, one `&mut` at a time, that catches it here.

**Block a task.** In `ask_async`, write `thread::sleep(meter.delay);` instead of the line with `.await`, and run `district`. On a
computer with 32 processor threads it printed:

```text
1000 meters asked, 0 silent
6403 ms
```

The fewer processor threads you have, the longer it takes. `thread::sleep` does not give its thread away, so only as many
meters are asked at once as there are threads. The limit does not help either: a task that never pauses cannot be stopped.
Nothing warns you about this.

## Short rules

- Waiting for many things: tasks. Much to compute: threads, or `tokio::task::spawn_blocking` from inside a task.
- In a task, nothing that blocks: no `std::thread::sleep`, no long computation.
- Every wait for the outside gets a limit.
- Lock for a short time, never across an `.await`. If you need two locks, take them in the same order everywhere. Otherwise two
  threads can wait for each other for ever: a **deadlock**. The compiler does not find that.
- A queue between tasks gets a size: `tokio::sync::mpsc::channel(32)`. When it is full, the sender waits, and your memory does
  not fill up.
- Before you put a future into `select!`, ask: what is lost if it stops here? `recv()` loses nothing. Its documentation says so
  under "Cancel safety".
- Dropping the handle of a `tokio::spawn` does not stop the task. Dropping a `JoinSet` stops all of its tasks.

## 5. Your turn

Seven tasks in [`code/src/lib.rs`](code/src/lib.rs): sums on several threads, results that come back in order, a counter for
many threads, jobs at the same time, a limit, and a collector that can be stopped.

```bash
cargo test -p concurrency -- --ignored
```

The tests with `start_paused` use a clock of their own: when all tasks wait, it jumps ahead. So a test of ten seconds takes no
time.

Stuck? There are [hints](hints.en.md); open one at a time.

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- `RwLock` lets in many readers or one writer. An atomic such as `AtomicU64` is a single number that threads can change without
  a lock.
- The compiler knows which types may go to another thread (`Send`) and which may be shared (`Sync`). `Rc` is neither.
- Optional: "Ownership, deeper" shows `Arc`, `Rc` and structs that keep a borrowed value.
