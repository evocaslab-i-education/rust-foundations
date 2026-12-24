---
id: D-261222-two-licences
status: accepted
date: 2026-12-24
reopen_when: material under another licence is taken into the course, or a reuser needs other terms
---

# Texts are CC BY 4.0, code is MIT OR Apache-2.0

## Context

The course is meant to be public and reused by other teachers. It holds two kinds of work: lesson texts and Rust code.
The course that inspired the topic list states no licence, so none of its text or code is copied.

## Drivers

- Teachers and communities should be able to share and adapt the lessons with as few conditions as possible.
- A learner may copy an example or an exercise into any project.

## Considered options

| Option | For | Against |
| --- | --- | --- |
| 1. CC BY 4.0 for texts, MIT OR Apache-2.0 for code | easiest to share and to mix with other material | two licences to explain; a copy may be sold or closed |
| 1a. The same with CC BY-SA 4.0 for texts | adaptations stay open | harder to mix with other material |
| 2. One CC licence for everything | one text to read | CC licences are not meant for software |
| 3. MIT OR Apache-2.0 for everything | simplest reuse | adapted lessons could be closed again |

## Decision

Option 1 (until 2026-12-24 it was 1a).
Texts are under CC BY 4.0 ([LICENSE-CONTENT.md](../../LICENSE-CONTENT.md)); code is under
[MIT](../../LICENSE-MIT) or [Apache-2.0](../../LICENSE-APACHE), at the reader's choice.

## Consequences

Whoever shares or changes the lesson texts credits the course and says what changed. Code can be reused in closed projects.
