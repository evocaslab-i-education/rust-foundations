# Self-check: a service for real users

Answer in your own words before you open an answer.

## A setting has a value that cannot be read. Why does the service not simply take the default?

### Answer

Somebody wanted something else and would never learn that it does not count. An error at the start, with the name of the variable, is found in a minute.

## The database is down. What do `/healthz` and `/readyz` answer, and what follows from that?

### Answer

`/healthz` says yes: a restart would not repair the database. `/readyz` says no, so new requests stay away until the database answers again.

## Why does a clean stop need the time limit for requests?

### Answer

It waits for the open requests. Without a limit one slow request could hold up the stop until `SIGKILL` cuts off everything.

## What belongs in the log line of a request, and what does not?

### Answer

Method, path, status and duration. Not the body, the headers or the query: passwords, keys and personal data travel there.

## Requests that take too long are missing in the log. Where do you look first?

### Answer

At the order of the layers. The log has to be added last, so that it is around the time limit.
