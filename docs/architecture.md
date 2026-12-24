# Architecture

```mermaid
flowchart LR
  map[course.yaml] --> tool[tools/course.py]
  blocks[blocks/ID: texts, examples, exercises] --> tool
  tool --> site[build/site: static pages]
  blocks --> cargo[cargo workspace: examples and exercise tests]
  cargo --> ci[CI: just check]
  tool --> ci
```

`course.yaml` is the catalogue of atomic blocks and the paths through it. Each block holds its texts and one crate.
`tools/course.py` checks the structure and builds the site; the block format and the exercise rules are in
[design.md](design.md). Nothing runs as a service and no learner data is stored.

Reviewed against the code on 2026-12-22.
