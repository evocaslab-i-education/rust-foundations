---
id: D-261222-two-licences
status: accepted
date: 2026-12-22
reopen_when: material under another licence is taken into the course, or a reuser needs other terms
---

# Texts are CC BY-SA 4.0, code is MIT OR Apache-2.0

## Context

The course is meant to be public and reused by other teachers. It holds two kinds of work: lesson texts and Rust code.
The course that inspired the topic list states no licence, so none of its text or code is copied.

## Drivers

- A teacher may adapt the lessons, and adaptations should stay open.
- A learner may copy an example or an exercise into any project.

## Considered options

| Option | For | Against |
| --- | --- | --- |
| 1. CC BY-SA 4.0 for texts, MIT OR Apache-2.0 for code | open lessons, free reuse of code | two licences to explain |
| 2. One CC licence for everything | one text to read | CC licences are not meant for software |
| 3. MIT OR Apache-2.0 for everything | simplest reuse | adapted lessons could be closed again |

## Decision

Option 1.
Texts are under CC BY-SA 4.0 ([LICENSE-CONTENT.md](../../LICENSE-CONTENT.md)); code is under
[MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at the reader's choice.

## Consequences

Changed lesson texts must be shared alike with attribution. Code can be reused in closed projects.
