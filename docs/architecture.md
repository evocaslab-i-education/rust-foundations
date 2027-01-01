# Architecture

![The course tool reads course.yaml and the blocks, builds the static site, and CI runs just check.](architecture/parts.svg)

Atlas draws the picture from [pictures.yaml](architecture/pictures.yaml): change the model, then run
`uv run --script tools/course.py architecture` (the command comes with `copier update`; then `just check` also
refuses an old picture).

`course.yaml` is the catalogue of atomic blocks and the paths through it. Each block holds its texts and one crate.
`tools/course.py` checks the structure and builds the site; the block format and the exercise rules are in
[design.md](design.md). Nothing runs as a hosted service on the network; `course.py serve` runs only on `127.0.0.1`,
`course.py mcp` runs over stdio, and `course.py check`, `course.py hint` and `course.py mcp` store learner progress
locally in `build/course-progress.json`.

Reviewed against the code on 2026-12-22.
