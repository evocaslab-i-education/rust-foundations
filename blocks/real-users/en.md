# Before the first real users

> **You need first:** [Backend](../backend/en.md).

A service that works for you can still hurt its first users: a password ends up in the log, nobody can find the request
that failed, one request asks for a million rows, or a second try books the same thing twice. And a program that calls you may not tell one error from another. Five small habits prevent
this. The idea of each one is the same in every language; the code here is Rust.

```bash
cargo run -p real-users     # two ready-made tools at work
cargo test -p real-users
```

## A secret that cannot be logged

A password, a token or the key of another service reaches the log mostly by accident: someone prints all the settings
to find a fault. "Be careful" does not last. Give the secret its own type, so that printing it shows nothing: the type
has a safe printed form and one clearly named way to read the text. Then every careless print is harmless, and a search
for that one name shows every place that uses the secret.

Do not show the first characters or the length "for debugging": both help someone who guesses.

In Rust, `#[derive(Debug)]` on the settings calls `Debug` of every field. A wrapper with its own `Debug` therefore
protects the whole struct. The crate [`secrecy`](https://docs.rs/secrecy/0.10.3/secrecy/) is a ready-made wrapper that
also wipes the text from memory; the example in [`code/src/main.rs`](code/src/main.rs) uses it. A secret type does not
help once you take the text out: never put the result of `expose_secret()` into a message.

## One id for each request

A user says "it failed at about ten". The log has thousands of lines from requests that ran at the same time. Give
each request an **id**, write it in every log line of that request and send it back in a header of the answer
(`x-request-id` is the usual name). The user, or the program that called you, quotes the id, and one search finds the
whole story.

A caller may send an id of its own, so that one id follows a request through several services. That text comes from
outside and goes into your log, so take it only when it is short and made of harmless characters. An id with a line
break or `status=200` in it can fake log lines. Otherwise make your own.

`tower-http` has layers for this (`SetRequestIdLayer`, `PropagateRequestIdLayer`); the example shows them. Note that
they keep whatever the client sent: the check is yours. In a service with `tracing`, put the id into a span, so that
every line inside it carries it.

## A page has a limit

`GET /readings` with ten rows today returns ten million after a year. Return a **page**: at most some number of items,
and a way to ask for the next ones. The client may ask for a size, but the server decides the maximum. A limit that the
client can raise without end is no limit.

"Skip 40, take 20" (offset paging) is easy and breaks when the list changes: delete one item from the first page, and
the second page skips another one. A **cursor** says "the items after id 40" and stays right. It also stays fast, since
a database finds id 40 through an index and does not count the rows before it. Answer with the next cursor only when
something follows, so that the client knows when to stop.

## A retry that is safe to repeat

A call to another service fails for a moment: a restart, a busy server, a lost packet. Trying again helps, if you
follow four rules.

- **A time limit for each try.** Without it one silent server holds your request for ever.
- **Wait longer each time, up to a cap**, and add a random part (**jitter**). If a thousand clients retry after exactly
  one second, they all arrive together and knock the server down again.
- **A small number of tries**, and only for failures that can change. "Wrong password" stays wrong.
- **Repeating must do no harm.** When the answer is lost, you do not know whether the work was done. Reading is safe to
  repeat; "store a reading" or "take money" is not.

For the last rule the client makes an **idempotency key**, a random text, and sends the same key with every try of one
operation. The server remembers the key with the result. The same key again gets the first result and does nothing
new. The same key with other data is a mistake of the client and is refused. Looking for the key and storing the work
must be one step: in memory under one lock, in a database with a unique constraint in the same transaction. A real
service also forgets old keys after some time, such as a day.

> A lift button shows the last rule: press it five times, and one lift comes. A parcel shows the third: if the address
> does not exist, sending the courier again changes nothing. Where the picture breaks: a button has one meaning, while
> your server must compare what came with the key.

## The same rule in a real library

Exercise 8 models idempotency in memory with three outcomes in `Recorded`. A real HTTP service maps those same three
cases to HTTP responses, and adds a few more because requests arrive over a network and take time to finish. For
example, the crate `evocaslab-keel` (0.12.0, `idempotency` feature) handles the key in middleware:

- **`Recorded::Created`** — the service runs the handler, stores the answer under the key and returns the normal
  success response (such as 200 or 201).
- **`Recorded::Replayed`** — the service skips the handler and sends back the saved status code and body from the first
  try.
- **`Recorded::KeyReused`** — the service refuses the request with **422** (`idempotency_key_reused`) and changes
  nothing.
- **Extra HTTP cases** — if a route requires a key and none is sent, the service answers **400**
  (`idempotency_key_missing`). If a second try arrives while the first is still running, it does not hold a lock across
  the whole handler: it answers **409** (`idempotency_in_progress`) so the client can wait and retry. If the key was
  already used but its response was not saved, it answers **409** (`idempotency_not_stored`) instead of running the work
  a second time.

Tests check this rule end to end by sending the same request twice with one key; in `evocaslab-keel`, the test helper
`assert_twice_is_once` verifies that the second call replays the first without repeating the side effect.

An idempotency key is not always the best tool. When the data itself has a natural unique identity — one booking per
seat, one account per email, or one record per external id — a **unique constraint** in the database is simpler and
stronger. It needs no key table or expiry window, and it stops duplicates even if a client sends a different key or
retries after old keys have been forgotten. Use an idempotency key when the same data can validly mean two separate
actions (such as two payments of the same amount, or two readings with the same numbers), where only the client knows
whether the second request is a retry.

## One shape for every error

The server of this course answers a failure with a line of text. A person can read it, but a program that calls you has
to guess: it cannot rely on a sentence, which somebody will one day reword. Give every error the same body:

```rust
#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<BTreeMap<&'static str, String>>,
    request_id: String,
}
```

- `code` is a fixed word that a program compares. A published one never changes.
- `detail` is a sentence for a person. It may be reworded at any time.
- `fields` says what is wrong with which part of the input, when that is known.
- `request_id` is the same id as in the log.

The status code still says what kind of failure it is. Build the answer in one place, so that no handler invents its
own. When the server itself is at fault (500), the cause goes into the log with the id, and the client gets only "it
failed" and the id. The whole program is in [`code/examples/errors.rs`](code/examples/errors.rs):

```bash
cargo run -q -p real-users --example errors
```

```text
422 {"code":"invalid","detail":"the request is not valid","fields":{"id":"`x` is not a number"},"request_id":"abc"}
404 {"code":"not_found","detail":"there is no such reading","request_id":"abc"}
request abc: the disk is gone
500 {"code":"internal","detail":"the server failed","request_id":"abc"}
```

## Exercises

Solve the eight exercises in [`code/src/lib.rs`](code/src/lib.rs): a secret, the choice of an id and the middleware
that uses it, the page limit and the cursor page, the waits, the retry and the idempotency key. Then run:

```bash
cargo test -p real-users -- --ignored
```

## Further reading

[Bulletproof Rust for the web](https://gruberb.github.io/bulletproof-rust-web/) is a short guide to Rust services
that do not fall over; read it after the exercises. The pages in the materials of this block give the background of
each subject.
