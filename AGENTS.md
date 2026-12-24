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

## Content rules

- Teaching text exists in Ukrainian (`uk.md`, the default) and English (`en.md`), kept in sync in the same commit.
  Code, identifiers, comments and file names are English.
- A block starts with `# <title>`, a blank line and the "you need first" box that links its `requires`.
- Blocks stand alone in their files: a block never refers to another block's code or example files. A core text may
  name the previous program ("last time the report came from a file").
- Every example runs and has a test.
- `slot` (default: the id) is the stable identity that progress in an LMS attaches to: never rename it. Raise
  `version` when a learner who finished the block should look again.
