# Course repo: one gate, the same locally and in CI.
set quiet := true
set positional-arguments := true

# List the recipes.
default:
    just --list

# Run the examples' tests.
test:
    cargo test --workspace --locked

# Format the Rust files.
fix:
    cargo fmt --all

# Install the git commit hook (prek runs the hook list on the changed files at commit).
hooks:
    uvx prek@0.5.12 install --scope repo

# The full gate: what CI runs. Every hook on all files, then the tests, then the site build.
check:
    uvx prek@0.5.12 run --all-files
    cargo test --workspace --locked
    uv run --script tools/course.py site

# Lint the Markdown files.
docs:
    npx --yes markdownlint-cli2@0.24.2 "**/*.md" "#node_modules" "#.venv" "#.worktrees" "#build" "#target"

# Check course.yaml, the blocks and the paths.
course:
    uv run --script tools/course.py check

# Build the static site into build/site.
site:
    uv run --script tools/course.py site

# HQ's gate name for the same full gate (every managed repo answers to `just q-check`).
q-check: check

# Print the changelog section for a release from the commits' `changelog:` lines: just changelog v0.2.0 [since-ref].
changelog tag since="":
    uv run --script tools/course.py changelog {{ tag }} {{ since }}

# Scan for risks before publishing (needs `ommascan` on PATH and OMMASCAN_RULES, its rules folder).
scan:
    ommascan scan static . --rules "${OMMASCAN_RULES:?set OMMASCAN_RULES to the ommascan rules folder}" --preset public --format result
