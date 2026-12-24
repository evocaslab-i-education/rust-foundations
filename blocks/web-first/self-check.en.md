# Self-check: a first web service

Answer in your own words before you open an answer.

## Why does `to_reading` build a line and call `parse_line`?

### Answer

The file and the network then have the same rules. A `day` with a space or a new line would otherwise be written into
the file, and the next start would fail to read it.

## What would happen if the handler did not call `pop()` after a failed save?

### Answer

The memory would hold a reading that the file does not, although the client was told that the request failed, and the
report would show it. The next save that works writes the whole list, the refused reading too; if the client sent it
again, it is there twice. Only a restart before such a save would drop it.

## A client gets 409, another one 500. What should each do?

### Answer

409: change the request, sending it again unchanged cannot help. 500: the request may be fine, so it can be tried again
later.

## Why can only the last parameter of a handler read the body?

### Answer

The body arrives once and reading it uses it up. `State` needs nothing from the body, so it comes first.

## Why do the handlers lock a `Mutex`, and what would go wrong without it?

### Answer

Several requests run at once over the same list. Two of them could both look at the last value and both add. The compiler
does not even let you change a value that several owners share without such a guard.

## Which lines of this block were a recipe?

### Answer

`async` with `.await` and `#[tokio::main]`, `Arc<Mutex<...>>`, and `#[derive(Serialize, Deserialize)]`.
