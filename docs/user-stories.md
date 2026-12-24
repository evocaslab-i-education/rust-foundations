# User stories: rust-foundations

Reviewed against the code on 2026-12-22.

One entry per goal a person reaches with the course. No story has its own automated acceptance test yet, so each is
`planned` here even where the feature exists; `just check` covers the exercises and the site build. The short table of
the same people is [use-cases.md](use-cases.md).

## Index

| Id | Goal | Actor | Status |
| --- | --- | --- | --- |
| US-1 | learn a block and know when an exercise is done | learner | planned |
| US-2 | give a group a path through the course | teacher | planned |

## US-1: learn a block and know when an exercise is done

```yaml
schema: 1
id: US-1
actor: learner
goal: learn a block and know when an exercise is done
why: so that progress does not depend on somebody reading the code
status: planned
accept:
  - gwt: Given a block's crate with unfinished functions, when its ignored tests are run, then they fail.
  - gwt: Given a correct solution, when the same tests are run, then they pass.
```

## US-2: give a group a path through the course

```yaml
schema: 1
id: US-2
actor: teacher
goal: give a group a path through the course
why: so that a group studies blocks in an order that respects what each one needs first
status: planned
accept:
  - gwt: Given a path in course.yaml with a block before one it requires, when the course is checked, then it fails.
```
