#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["markdown-it-py>=3.0.0", "pyyaml>=6.0.2"]
# ///
"""Check a course (format `course/1`), build its site and print its changelog.

Usage:
    course.py check [--root DIR]          the structure of course.yaml, the blocks and the paths
    course.py site [--root DIR] [--out D] static HTML in build/site, one tree per language
    course.py changelog TAG [SINCE]       the release section from the commits' `changelog:` lines
"""

import argparse
import html
import re
import shutil
import subprocess
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import NotRequired, TypedDict, cast

import yaml
from markdown_it import MarkdownIt

FORMAT = "course/1"
KINDS = {"lesson", "practice", "setup", "reference"}
STATUSES = {"stub", "draft", "ready"}
COVERAGE = {"covered", "partial", "missing"}
SOURCE_SUFFIXES = {".md", ".py", ".rs", ".toml", ".txt", ".sh", ".ps1"}
# The "you need first" line per language: (lead, text for a block with no requirement).
NEED_BOX = {
    "uk": ("**Спочатку потрібно:**", "нічого, цей блок можна починати одразу."),
    "en": ("**You need first:**", "nothing, you can start this block right away."),
}
FOREIGN_REF = re.compile(r"\.\./([a-z0-9-]+)/([^)\s]*)")
SLUG = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
CHANGE_LINE = re.compile(r"^changelog:[ \t]*(?P<text>.+?)\s*$", re.IGNORECASE | re.MULTILINE)
SEPARATOR = "\x1e"
# Pages beside a block text: <name>.<lang>.md.
COMPANIONS = ("hints", "self-check")
PAGE = """<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
:root{{color-scheme:light dark}}
body{{max-width:46rem;margin:2rem auto;padding:0 1rem;font:1.05rem/1.6 system-ui,sans-serif}}
pre{{overflow:auto;padding:.8rem;border:1px solid #8886;border-radius:6px}}
table{{border-collapse:collapse}}td,th{{border:1px solid #8886;padding:.2rem .6rem}}
</style>
</head>
<body>
<nav>{nav}</nav>
<main>
{body}
</main>
</body>
</html>
"""


class Block(TypedDict):
    """One atomic block of the catalogue."""

    id: str
    kind: str
    level: int
    requires: list[str]
    provides: list[str]
    tags: list[str]
    status: str
    title: dict[str, str]
    coverage: NotRequired[str]
    slot: NotRequired[str]
    variant: NotRequired[str]
    version: NotRequired[int]


class CoursePath(TypedDict):
    """An ordered route through the blocks."""

    id: str
    title: dict[str, str]
    blocks: list[str]


class Course(TypedDict):
    """The parts of course.yaml that the tools read; other keys are the course's own."""

    format: str
    course: str
    language: str
    languages: list[str]
    blocks: list[Block]
    paths: list[CoursePath]


def load(root: Path) -> Course:
    """Read course.yaml."""
    return cast("Course", yaml.safe_load((root / "course.yaml").read_text(encoding="utf-8")))


def requires_cycle(course: Course) -> list[str]:
    """Return one cycle of `requires` as block ids (the first repeated at the end), or []."""
    graph = {block["id"]: block["requires"] for block in course["blocks"]}
    done: set[str] = set()

    def visit(node: str, trail: list[str]) -> list[str]:
        if node in trail:
            return [*trail[trail.index(node) :], node]
        if node in done or node not in graph:
            return []
        for following in graph[node]:
            found = visit(following, [*trail, node])
            if found:
                return found
        done.add(node)
        return []

    for start in graph:
        found = visit(start, [])
        if found:
            return found
    return []


def need_box(course: Course, block: Block, lang: str) -> str:
    """Return the expected "you need first" line of a block in one language."""
    titles = {other["id"]: other["title"].get(lang, other["id"]) for other in course["blocks"]}
    lead, nothing = NEED_BOX[lang]
    if not block["requires"]:
        return f"> {lead} {nothing}"
    links = ", ".join(f"[{titles.get(r, r)}](../{r}/{lang}.md)" for r in block["requires"])
    return f"> {lead} {links}."


def catalogue_problems(course: Course) -> list[str]:
    """Return what is wrong in course.yaml alone."""
    problems: list[str] = []
    if course.get("format") != FORMAT:
        problems.append(f"course.yaml: expected `format: {FORMAT}`, got {course.get('format')!r}")
    ids = [block["id"] for block in course["blocks"]]
    problems += [f"{i}: duplicate block id" for i in sorted({i for i in ids if ids.count(i) > 1})]
    known = set(ids)
    places: dict[tuple[str, str], str] = {}
    for block in course["blocks"]:
        name = block["id"]
        if not SLUG.match(name):
            problems.append(f"{name}: the id is not a lower-case slug")
        if block["kind"] not in KINDS:
            problems.append(f"{name}: unknown kind {block['kind']}")
        if block["status"] not in STATUSES:
            problems.append(f"{name}: unknown status {block['status']}")
        if not block["provides"]:
            problems.append(f"{name}: provides nothing")
        if block.get("version", 1) < 1:
            problems.append(f"{name}: version starts at 1")
        problems += [f"{name}: requires unknown {r}" for r in block["requires"] if r not in known]
        place = (block.get("slot", name), block.get("variant", ""))
        if place in places:
            problems.append(f"{name}: same slot and variant as {places[place]}")
        places[place] = name
    cycle = requires_cycle(course)
    if cycle:
        problems.append(f"cyclic requires: {' -> '.join(cycle)}")
    problems += [
        f"path {path['id']}: unknown block {block_id}"
        for path in course["paths"]
        for block_id in path["blocks"]
        if block_id not in known
    ]
    return problems


def foreign_references(root: Path, course: Course, block: Block) -> list[str]:
    """Return references into another block's files, except the text of a required block."""
    texts = {f"{lang}.md" for lang in course["languages"]}
    bad: list[str] = []
    for file in sorted((root / "blocks" / block["id"]).rglob("*")):
        if not file.is_file() or file.suffix not in SOURCE_SUFFIXES or "target" in file.parts:
            continue
        for match in FOREIGN_REF.finditer(file.read_text(encoding="utf-8")):
            other, target = cast("tuple[str, str]", match.groups())
            if other == block["id"] or (other in block["requires"] and target in texts):
                continue
            bad.append(f"{block['id']}: refers to {other}/{target}")
    return bad


def coverage_problems(root: Path, block: Block) -> list[str]:
    """Return how the examples of a block disagree with its `coverage` and tests."""
    folder = root / "blocks" / block["id"]
    examples = sorted(folder.glob("ex_*.py"))
    problems = [
        f"{block['id']}: {example.name} has no test"
        for example in examples
        if not (folder / f"test_{example.name}").is_file()
    ]
    coverage = block.get("coverage")
    if coverage is None:
        return problems
    has_code = bool(examples) or (folder / "code" / "Cargo.toml").is_file()
    if coverage not in COVERAGE:
        problems.append(f"{block['id']}: unknown coverage {coverage}")
    elif coverage == "missing" and has_code:
        problems.append(f"{block['id']}: coverage is missing, but it has examples")
    elif coverage != "missing" and not has_code:
        problems.append(f"{block['id']}: coverage is {coverage}, but it has no example")
    return problems


def file_problems(root: Path, course: Course) -> tuple[list[str], list[str]]:
    """Return (errors, warnings) about the block folders."""
    errors: list[str] = []
    warnings: list[str] = []
    listed = {block["id"] for block in course["blocks"]}
    on_disk = {path.name for path in (root / "blocks").iterdir() if path.is_dir()}
    errors += [f"{name}: folder is not in course.yaml" for name in sorted(on_disk - listed)]
    errors += [f"{name}: no folder in blocks/" for name in sorted(listed - on_disk)]
    used = {block_id for path in course["paths"] for block_id in path["blocks"]}
    for block in course["blocks"]:
        if block["id"] not in on_disk:
            continue
        for lang in course["languages"]:
            file = root / "blocks" / block["id"] / f"{lang}.md"
            missing = errors if block["id"] in used else warnings
            if not block["title"].get(lang):
                missing.append(f"{block['id']}: no title.{lang}")
            if not file.is_file():
                missing.append(f"{block['id']}: no {lang}.md")
                continue
            lines = file.read_text(encoding="utf-8").split("\n")
            if not lines[0].startswith("# "):
                errors.append(f"{block['id']}/{lang}.md: no title line")
            # line 0 is the title, line 1 is blank, line 2 is the box
            if lang in NEED_BOX and lines[2:3] != [need_box(course, block, lang)]:
                errors.append(f"{block['id']}/{lang}.md: stale 'you need first' box")
        errors += foreign_references(root, course, block)
        errors += coverage_problems(root, block)
    return errors, warnings


def check(root: Path) -> tuple[list[str], list[str]]:
    """Return (errors, warnings) of the whole course."""
    course = load(root)
    errors, warnings = file_problems(root, course)
    return catalogue_problems(course) + errors, warnings


def render(markdown: str) -> str:
    """Render a block text; links to other block texts point to their pages."""
    parser = MarkdownIt("commonmark", {"html": False}).enable("table")
    body = cast("str", parser.render(markdown))
    return re.sub(r'href="(?![a-z]+:)([^"#]*)\.md(#[^"]*)?"', r'href="\1.html\2"', body)


def page(lang: str, title: str, nav: str, body: str) -> str:
    """Wrap a body in the page layout."""
    return PAGE.format(lang=lang, title=html.escape(title), nav=nav, body=body)


def build_companions(root: Path, out: Path, course: Course, block: Block, lang: str) -> int:
    """Write the pages a block text links to (hints, self-check). Return their count."""
    pages = 0
    for name in COMPANIONS:
        source = root / "blocks" / block["id"] / f"{name}.{lang}.md"
        if not source.is_file():
            continue
        links = [f'<a href="{lang}.html">{html.escape(block["title"].get(lang, block["id"]))}</a>']
        links += [
            f'<a href="{name}.{other}.html">{other}</a>'
            for other in course["languages"]
            if other != lang
        ]
        text = page(
            lang,
            block["title"].get(lang, block["id"]),
            " · ".join(links),
            render(source.read_text(encoding="utf-8")),
        )
        _ = (out / "blocks" / block["id"] / f"{name}.{lang}.html").write_text(
            text, encoding="utf-8"
        )
        pages += 1
    return pages


def build_site(root: Path, out: Path) -> int:
    """Write the site: index.html per language and one page per block. Return the page count."""
    course = load(root)
    marker = out / ".course-site"
    if out.exists():
        # The folder is cleared, so it must be an empty one or an earlier build.
        if any(out.iterdir()) and not marker.is_file():
            message = f"{out} is not empty and not an earlier site build"
            raise SystemExit(message)
        shutil.rmtree(out)
    _ = shutil.copytree(
        root / "blocks",
        out / "blocks",
        ignore=shutil.ignore_patterns("*.md", "__pycache__", "target", ".*"),
    )
    _ = marker.write_text("built by tools/course.py site\n", encoding="utf-8")
    titles = {block["id"]: block["title"] for block in course["blocks"]}
    name = course["course"]
    pages = 0
    for lang in course["languages"]:
        sections: list[str] = []
        for path in course["paths"]:
            hrefs = {b: f"blocks/{b}/{lang}.html" for b in path["blocks"]}
            items = "".join(
                f'<li><a href="{href}">{html.escape(titles[b].get(lang, b))}</a></li>'
                for b, href in hrefs.items()
            )
            heading = html.escape(path["title"].get(lang, path["id"]))
            sections.append(f"<h2>{heading}</h2>\n<ol>{items}</ol>")
        languages = " · ".join(
            f'<a href="index.{other}.html">{other}</a>' for other in course["languages"]
        )
        body = f"<h1>{html.escape(name)}</h1>\n" + "\n".join(sections)
        _ = (out / f"index.{lang}.html").write_text(
            page(lang, name, languages, body), encoding="utf-8"
        )
        pages += 1
        for block in course["blocks"]:
            source = root / "blocks" / block["id"] / f"{lang}.md"
            if not source.is_file():
                continue
            links = [f'<a href="../../index.{lang}.html">{html.escape(name)}</a>']
            links += [
                f'<a href="{other}.html">{other}</a>'
                for other in course["languages"]
                if other != lang
            ]
            target = out / "blocks" / block["id"] / f"{lang}.html"
            text = page(
                lang,
                block["title"].get(lang, block["id"]),
                " · ".join(links),
                render(source.read_text(encoding="utf-8")),
            )
            target.parent.mkdir(parents=True, exist_ok=True)
            _ = target.write_text(text, encoding="utf-8")
            pages += 1 + build_companions(root, out, course, block, lang)
    _ = shutil.copyfile(out / f"index.{course['language']}.html", out / "index.html")
    return pages


def entries(messages: list[str]) -> list[str]:
    """Return the changelog lines of the messages, oldest first, without `none` lines."""
    found: list[str] = []
    for message in messages:
        match = CHANGE_LINE.search(message)
        if match is None:
            continue
        text = match.group("text")
        if not text.lower().startswith("none"):
            found.append(text)
    return found


def section(tag: str, day: str, lines: list[str]) -> str:
    """Render one release section of CHANGELOG.md."""
    body = "\n".join(f"- {line}" for line in lines) or "- No changes visible to students."
    return f"## {tag} ({day})\n\n{body}\n"


def git_output(root: Path, *arguments: str) -> str:
    """Run git in the course folder; an empty string when it fails."""
    result = subprocess.run(  # noqa: S603 - fixed program, no shell
        ["git", "-c", "core.fsmonitor=false", "-C", str(root), *arguments],  # noqa: S607 - git from PATH
        check=False,
        capture_output=True,
        text=True,
    )
    return result.stdout if result.returncode == 0 else ""


def changelog(root: Path, tag: str, since: str) -> str:
    """Return the section for `tag`, from the commits since `since` or the last tag."""
    since = since or git_output(root, "describe", "--tags", "--abbrev=0").strip()
    rev_range = f"{since}..HEAD" if since else "HEAD"
    log = git_output(root, "log", "--reverse", f"--format=%B{SEPARATOR}", rev_range)
    messages = [message for message in log.split(SEPARATOR) if message.strip()]
    day = datetime.now(tz=UTC).strftime("%Y-%m-%d")
    return section(tag, day, entries(messages))


class Arguments(argparse.Namespace):
    """The parsed command line."""

    command: str = ""
    root: Path = Path()
    out: Path | None = None
    tag: str = ""
    since: str = ""


def main(argv: list[str]) -> int:
    """Run one subcommand."""
    parser = argparse.ArgumentParser(description="Course tools for format course/1.")
    _ = parser.add_argument("--root", type=Path, default=Path(), help="the course folder")
    commands = parser.add_subparsers(dest="command", required=True)
    _ = commands.add_parser("check", help="check course.yaml, the blocks and the paths")
    site = commands.add_parser("site", help="build the static site")
    _ = site.add_argument("--out", type=Path, help="default: build/site")
    log = commands.add_parser("changelog", help="print a release section")
    _ = log.add_argument("tag")
    _ = log.add_argument("since", nargs="?", default="")
    args = parser.parse_args(argv, namespace=Arguments())
    if args.command == "site":
        out = args.out or args.root / "build" / "site"
        print(f"site: {build_site(args.root, out)} pages in {out}")
        return 0
    if args.command == "changelog":
        print(changelog(args.root, args.tag, args.since), end="")
        return 0
    errors, warnings = check(args.root)
    for warning in warnings:
        print(f"warning: {warning}", file=sys.stderr)
    for error in errors:
        print(error, file=sys.stderr)
    print(f"course check: {len(errors)} errors, {len(warnings)} warnings")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
