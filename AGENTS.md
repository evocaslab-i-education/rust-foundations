# Instructions for AI agents

This repo holds the student-facing materials of the course "Rust Foundations". Keep it simple; make the smallest change
that solves the task.

## Privacy rule

- No student data in git: no names, e-mails, chat logs, submissions, grades or notes about a person. Use made-up names
  in examples.
- No solutions to exercises here: they live in a private teacher repo.
- Third-party course texts are never copied. Write original text and code.

## Workflow

1. Never edit on `main`: work in a branch inside a worktree.
2. `just check` is the gate (the hooks of `.pre-commit-config.yaml` on all files, then the tests and the site); CI runs
   the same recipe. `just hooks` installs the commit hook.
3. Do not edit `CHANGELOG.md` in a branch. Put a `changelog: <one line a student can see>` line in the commit message
   (`changelog: none` for an internal change); `just changelog <tag>` prints the release section.

## Development flow

dev-flow: notes. The steps are in [docs/dev-flow.md](docs/dev-flow.md); the Atlas model
`docs/architecture/dev-flow/` shows them.

- T0 commit: the `prek` hooks of `.pre-commit-config.yaml`. T1 push: `just check`, advisory. T2 landing: `just check`
  on the merged tree; CI runs `.github/workflows/check.yml`. T3 after merge: none. T4 nightly: none. A red one blocks a
  release tag, never a landing.
- A refusal at commit or landing is fixed at its cause, then run again. Never `--no-verify` or `SKIP=`, never a
  hand-written push to main; a weakened gate needs a `Gate-change:` line.
- Conformance: dev-flow
- WIP is committed (T0) and pushed. An unlanded or WIP branch merges `origin/main` first, then continues, and lands
  only by the dev flow.

## Content rules

- Teaching text exists in Ukrainian (`uk.md`, the default) and English (`en.md`), kept in sync in the same commit.
  Code, identifiers, comments and file names are English.
- Russian (`ru.md`) stands beside them, with the words of [docs/russian-words.md](docs/russian-words.md); change it
  with the others. The site has no Russian until `languages` in `course.yaml` names `ru`. That needs a text in every
  block (`container` and `real-users` have none yet) and a `ru.yaml` in `tools/course_words/`, which comes with an update of
  the course template.
- A block starts with `# <title>`, a blank line and the "you need first" box that links its `requires`.
- Blocks stand alone in their files: a block never refers to another block's code or example files. A core text may
  name the previous program ("last time the report came from a file").
- Every example runs and has a test.
- `requires` names only what the text or its exercises really use; the reading order stands in `paths`, and a path
  keeps the order of `requires`.
- A deep dive is a block with `importance: optional` and `needed_by` (which blocks make it useful, and when); a core
  block never requires an optional one.
- A topic may come back: the first block teaches enough to use it, a later one has
  `deepens: {block: <first>, adds: {<lang>: ...}}` and requires the first, directly or not. The first text may leave
  things out, never say something the later one takes back. Put another block between the two, and give the first a
  `quiz.yaml`.
- `quiz.yaml` (`format: quiz/1`): an `id` is never renamed or reused; raise `rev` when a question means something
  else. Ask only what the block teaches, explain each answer, and keep the right choice from being the longest. Code in
  a question compiles, fails or prints exactly as stated: run it with the course's toolchain first. A question never
  reuses the name of an exercise function.
- `pictures.yaml` (`format: pictures/1`): diagrams that Atlas draws into the text. In every language file a paragraph of
  its own, `[<caption>](pictures.yaml#<id>)`, says where. A picture has `id`, `words` (all it shows, in words),
  `elements` and `relations`; its texts are one per language, and it fits a phone. Copy
  `blocks/backend/pictures.yaml` to start. Add one only if it says something faster than a sentence.
- `self-check.<lang>.md` and `hints.<lang>.md` exist in every language with the same questions; a `quiz.yaml` can take
  the place of the self-check, and a hint never holds code of the solution.
- An exercise to write is a function with a doc comment `/// Exercise <n>.` and only `todo!()`; its test is
  `exercise_<n>_..` in a test file with `exercise` in the name.
- An exercise to complete gives a part of the body: `/// Exercise <n> (complete).`, then given code with one `todo!()`
  gap or more. It is solved when no gap is left. Check that a test fails while a gap is left: the tool cannot see
  that.
- `slot` (default: the id) is the stable identity that progress in an LMS attaches to: never rename it. Raise
  `version` when a learner who finished the block should look again.

## Tasks live in HQ

This repo keeps no `docs/backlog/B-*.md` files: its tasks live in HQ's backlog (`backlog_repo.source = hub`,
exported at `a1aad1706381c880a350758cb623009f8d73fe36`). Pick, claim, note, file and close them with the `hq` MCP (`backlog_next`,
`backlog_file`, `backlog_done`) or `hq backlog`; the `no-backlog-files` hook refuses an item file. The old
text of an item: `git show a1aad1706381c880a350758cb623009f8d73fe36:docs/backlog/<id>.md`. Practice: `tasks-in-hq` in HQ's
`practices/` (no link: HQ is private and this file may be public).
