# Self-check: errors, deeper

Answer in your own words before you open an answer.

## Why put the cause into `source` and not into the message?

### Answer

A report walks the chain and prints each link once. With the cause also in `Display` it appears twice, and a program
cannot separate the part for the client from the part for the log.

## When would you choose `thiserror`, and when `anyhow`?

### Answer

`thiserror` when a caller has to tell the cases apart, as in a library. `anyhow` in an application that only reports.

## What would happen if a library returned `anyhow::Error`?

### Answer

A caller could not `match` on the cases and would have to downcast, guessing which types are inside.
