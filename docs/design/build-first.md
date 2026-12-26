# Build first: a new structure for the course

Status: agreed direction, 2026-12-24. All blocks of the map are built except `api-contract`; what changed on the way is
under [Changes while building](#changes-while-building). [design.md](../design.md) says what the course is today.

## Decision

The course follows **one small program that grows**, in fourteen core blocks. Every core block starts from something that
runs and ends with something that runs. A learner has a useful program after block 1 and a web service after block 5.
Deeper topics are separate optional blocks, and each one names the moment in the project that makes it useful.

Today the map is a chain of twelve topics: the first web service is block 10 and the learner's own project is block 12.

## What the evidence says

Read on 2026-12-24. Pages or abstracts [7] to [10], [12] and [13] were opened. The others, [1] to [6] and [11], were read
**as search summaries only**, so treat their numbers as direction. No full paper was read.

### Studies

| Finding | Source | What it means here |
| --- | --- | --- |
| Project-based teaching beat traditional teaching on achievement (mean effect 0.71; 30 articles, 12,585 students) | Chen and Yang 2019 [1] | A project is a sound backbone. Few of these studies are about programming, and it says nothing about Rust |
| Novices learn more from explicit guidance than from searching for a solution alone | Kirschner, Sweller and Clark 2006 [2], a review that critics dispute | "Here is a project, go" is the wrong kind of build-first |
| Studying worked solutions helps novices; the gain shrinks as skill grows; removing the steps gradually works | Expertise reversal and fading: Salden et al. 2010 [3] | The first steps are shown in full, the later ones are not |
| Predict, run, investigate, modify, make: better post-test than a control group (13 schools, 493 pupils aged 11 to 14) | Sentance, Waite and Kallia 2019 [4] | The shape of a block, below. The authors are the method's developers, and adults may differ |
| Being asked to explain a thing to yourself helps (g = 0.55, 69 effects) | Bisra et al. 2018 [5] | Every block asks "why" before it shows the answer |
| Trying a problem before the explanation helps (g = 0.36, 53 studies) | Sinha and Kapur 2021 [6] | An ownership error may come before the theory, if the explanation follows at once |
| Rust learners cannot say why a rejected program would be unsafe; a lesson that shows this raised scores by 9 % (N = 342, d = 0.56) | Crichton, Gray and Krishnamurthi 2023 [7] | Ownership is taught from "what would go wrong in memory", not as a list of compiler rules |
| A first programming course rebuilt as a spiral, with a new topic order and planned recall: about 9 % higher on the final exam, and 9.2 % more students went on to the next course | Lionelle et al. 2022 and a thesis [8], one university | The closest support for returning to a topic in passes. Order and recall changed together, so the self-checks matter as much as the order |

No study was found that changes only the order of topics, and none for Rust. The recommendation is therefore a judgment
that fits the evidence, not a proven result.

### Opinion and common practice

- The official Rust book mixes both: chapters 2, 12 and 21 are projects, the others are concepts. It opens with a small
  game before the concepts and lets careful readers skip it [9].
- Google's Rust course shows references on day one of its four basic days, and teaches memory management and borrowing on
  day three [10].
- "100 Exercises To Learn Rust" uses one theme, tickets, from a struct to an asynchronous API [11].
- In interviews by the Rust project (June 2026), people said the borrow checker "clicked" only after writing a lot of
  Rust, and experienced developers advised learners to clone freely and optimise later [12]. Other teachers call clone a
  habit that hides design problems [13].

## Structures compared

| | A. Topic first (today) | B. Project only | C. Guided project, topics in passes (chosen) |
| --- | --- | --- | --- |
| Shape | all of ownership, then all of traits, ... then a project | one large project; the learner looks things up | one project in small shown steps; a topic comes back deeper when needed |
| First useful program | block 12 | hour 1 | hour 1 |
| First web service | block 10 | any time | block 5 |
| Strong side | complete and easy to look up; no forward references | motivation, real decisions | early result with guidance; depth has a reason |
| Weak side | long wait; `Pin` and `Cow` before any use for them; easy to quit | copying, gaps nobody notices, ownership errors without help | a topic is spread over blocks; more writing and more duplicated code |
| Best for | people who know Rust and want one topic | experienced programmers | the course's audience: people new to Rust |

**A** is rejected as the main route, but its strength is kept: optional blocks stay complete topics that can be read
alone. **B** is rejected because it is the unguided form that the evidence warns about.

### Where C can fail, and what the design does

| Risk | Answer | How we would notice |
| --- | --- | --- |
| Learners copy the shown steps and understand nothing | They predict the output before each run. Each block has a "break it" step with a real compiler error. The exercises use *another* problem, so the shown code does not solve them. The self-check asks why | A learner passes the build steps but fails the exercises |
| Ownership errors come before the explanation | Blocks 1 and 2 pass data with `&` in signatures that are given. One short box says what E0382 means and where the reason is taught. `clone()` is allowed until block 3, which removes one and shows what it cost. Block 3 comes directly after | Count E0382, E0499, E0502 and E0505 in the exercises of blocks 1 and 2: the target is none |
| Recipes used before they are understood (`async`, `Arc<Mutex<_>>` in block 5) | They are marked "a recipe for now", with one sentence on what it does and a link to the block that explains it. At most three per block | Self-check question: "which lines were a recipe?" |
| A topic is hard to find again | Each deep block is whole; the tree and an index by topic stay | Learners ask where a topic is |
| The same project code in many blocks drifts | Each block has its own complete, tested copy. Copies are small (tens of lines at first, about 600 in the last) and change only on purpose | The tests of a block fail |
| Skipped optional blocks leave gaps | A core block never requires an optional one, and the check enforces it | `check` fails |

## The project: Meterbook

A program that keeps the readings of household meters (electricity, water, gas), shows how much was used and what it
costs. It starts as two numbers on a command line and ends as a service that several devices send readings to.
The name is a working name. All data is made up.

Why this one:

- It is useful after ten minutes: `1200 1340` gives `used 140`.
- It has real rules: a reading never goes down, except when a meter is replaced. That gives good errors, good types and
  good property tests.
- Its problems are the ones a real service has. A phone without a connection sends the same reading twice; two people send
  different readings for one day; a price changes in the middle of a month.
- It needs no account, no LLM, no paid service and no network after setup.
- It is not a newsletter, a ticket system, a task list or a library of books. The current blocks use a help desk ticket
  queue, which is close to the theme of [11]; that example goes away.
- A lending app was considered and dropped: "borrow" would then mean two things in a Rust course.

Shape from block 6 on: a library with the rules, and two thin programs over it, a command line and a web server. So the
route without web never meets server code.

**Offline.** Setup installs the pinned toolchain and runs `cargo fetch --locked`; after that `cargo --offline` works.
Blocks 1 to 4 use only the standard library. The SQLite driver compiles C code, so setup checks for a C compiler. Only
the optional container block needs Docker, and it downloads its base images once.

## The shape of a core block

1. **Run it.** One command, the finished program of this block, its output.
2. **Predict.** Two inputs: write down what will happen, then run.
3. **Build.** Three to five shown steps from the last program to this one. Each step runs. Early blocks show the whole
   step; from block 6 the last step gives only the goal and the test.
4. **Break it.** One change that does not compile or gives a wrong answer, the real message, and why.
5. **Your turn.** Exercises with tests, on another problem than Meterbook. They are the graded part.
6. **Self-check.** Questions with answers, at least one "why" and one "what would happen if".
7. **Go deeper.** The optional blocks that this point makes useful, one line each.

Shown build steps are teaching text, not solutions. The next block's program contains the build steps of this one but
never an exercise solution; those stay in the private teacher repo.

## The map

Hours are rough guesses for a person who can program but is new to Rust. They must be replaced by measured times from
the first learners.

### Core

| # | Block | What runs at the end | New ideas | Requires | Hours |
| --- | --- | --- | --- | --- | --- |
| 1 | `intro` | `cargo run -p intro -- 1200 1340` prints the units used, and a clear message for bad input | function, `if`, `match` on a parse result, one test | none | 2 |
| 2 | `basics` | a report from a file of readings: use per period, highest period | struct, enum, `Vec`, loop, `Option`, text | `intro` | 4 |
| 3 | `ownership` | `add` puts a reading into the file; the report shows it | move, borrow, `&mut`, slices, when to clone | `basics` | 5 |
| 4 | `errors` | a damaged file gives the line number, the reason and exit code 2 | `Result`, `?`, an error enum | `ownership` | 4 |
| 5 | `web-first` (new) | a server on localhost: send a reading with `curl`, get the report as JSON | routes, JSON, shared state, status codes; `async` as a recipe | `errors` | 4 |
| 6 | `testing` | the same command line over a tested library; a broken rule fails a test | library and binary, unit, table and integration tests, a fake clock | `iterators` | 4 |
| 7 | `traits` | the report shows costs, with a flat or a day and night price | traits, generics, derive, a first `dyn` | `errors` | 5 |
| 7a | `iterators` (new, added 2026-12-26) | units by month, the months with the most | closures, `map`, `filter_map`, `collect`, `BTreeMap` with `entry` | `traits` | 4 |
| 8 | `idioms` | a meter id cannot be used as a reading, and bad input stops at the edge | newtypes, parsing into types, states as enums | `testing` | 4 |
| 8a | `ecosystem` | the same report as text or JSON, for a chosen period, with a help text | choosing a crate, dates, `serde`, `clap` | `idioms` | 4 |
| 9 | `backend` | the server keeps its data in SQLite; the same reading sent twice is stored once | SQL with bound values, migrations, transactions, one error type for the API | `web-first`, `testing`, `idioms` | 6 |
| 9a | `concurrency` | many meters are asked at once, with a limit, and the work can be stopped | threads, channels, locks, tasks, cancellation | `iterators`, `web-first` | 5 |
| 10 | `service` | the server starts from checked settings, logs each request, reports its health, limits input and stops cleanly | configuration, logs, health, limits, shutdown | `backend`, `concurrency` | 6 |
| 11 | `capstone` | the learner's own program | choosing a small scope, review | `ecosystem`, `idioms` | 12 |

Together about 69 hours by the same guess: 19 to the first web service, 12 for the own project.

### Optional

| Block | Contents | Open it when | Needed by | Requires | Hours |
| --- | --- | --- | --- | --- | --- |
| `ownership-deep` (new, split) | lifetimes in structs, `Box`, `Rc`, `Arc`, cells, `Cow`, `Pin` | a list must hold different price rules, or a struct should keep a borrowed text | `traits` | `ownership` | 4 |
| `tooling` (new, split) | workspaces, features, nextest, dependency checks, property test libraries | the project gets its first larger dependencies | `capstone` | `testing` | 3 |
| `errors-deep` (new, split) | cause chains, `thiserror`, `anyhow` | a storage error must keep its cause for the log and hide it from the client | `backend` | `errors`, `traits` | 2 |
| `traits-deep` (new, split) | `Sized`, dyn compatibility, `PhantomData`, operator traits | the compiler refuses a `dyn` price rule | `idioms` | `traits` | 3 |
| `idioms-deep` (new, split) | typestate, builder, sealed traits, `mem::take`, `impl Trait` | other people will call your library | `capstone` | `idioms` | 3 |
| `api-contract` (not written) | error codes and request ids, paging, API versions, OpenAPI, gRPC in short | a second program calls your API | `backend` | `backend` | 3 |
| `auth` (new) | device keys, storing only a digest, passwords, sessions, what to log | someone else can reach the server | `service` | `backend` | 4 |
| `container` (new, split) | image in two stages, small runtime, non-root user, health command | the service must run on another machine | `service` | `service` | 3 |
| `release` (new) | checks in CI, a migration that old and new versions survive, backup and restore, going back | real data must survive an update | `service` | `service` | 3 |

`auth` uses two facts about hashing and repeats them, so it does not require `ecosystem`.

### Changes while building

Decided on 2026-12-27, after the blocks were written:

- **`concurrency` is core.** `service` stops cleanly with tasks, `select!` and a cancellation token. As an optional block it
  would leave `service` with three recipes that nobody explained, and a core block may not require an optional one.
- **`ecosystem` is core and contains what `cli` was meant to teach.** The learner's own project uses `serde`, `thiserror`
  and a command line with help. A separate `cli` block would repeat it, and `service` does not need one: it reads its
  settings from environment variables.
- **`api-contract` is not written.** Nothing in the course calls the API as a second program yet. Write it when
  something does.

### Paths

| Path | Blocks | Hours |
| --- | --- | --- |
| `quick-start` | `intro`, `basics`, `ownership`, `errors`, `web-first` | 19 |
| `standard` (id kept) | the core blocks and the optional ones, each where it becomes useful | not summed |
| `full-service` | all core blocks, `auth`, `container`, `release` | 79 |
| `no-web` | the core blocks without `web-first`, `backend`, `concurrency`, `service` | 48 |

A path may contain optional blocks: listing one makes it part of that route.

## From zero to production

| Question a running service must answer | Block |
| --- | --- |
| Does one thin path work end to end? | `web-first` |
| Is outside input checked once, at the edge? | `errors`, `idioms`, `backend` |
| Does the data survive a restart and a change of the schema? | `backend`, `release` |
| What happens when a client sends the same thing twice? | `backend` |
| Do tests cover the rules and the HTTP interface? | `testing`, `backend` |
| Are settings checked at start? | `service` |
| Can I see what it is doing, and whether it is healthy? | `service` |
| Is every input, wait and queue bounded? | `service`, `concurrency` |
| Who may call it? | `auth` |
| Can another machine run it, and can I go back? | `container`, `release` |

The book *Zero To Production In Rust* was not used for this design.

## What happens to the current blocks

"Version 2" uses the existing `version` key: a learner who finished the block is asked to look again.

| Block | Action | Details |
| --- | --- | --- |
| `intro` | keep the id, rewrite, version 2 | a stub today |
| `basics` | keep the id, rewrite, version 2 | the short part on moves becomes a box; the topic is taught in `ownership` |
| `ownership` | keep the id, split, version 2 | rules, moves, borrows and slices stay; the rest moves to `ownership-deep`. Conversions: `TryFrom` to `idioms`, `From` to `errors-deep` |
| `traits` | keep the id, split, version 2 | `Sized`, dyn compatibility, `PhantomData`, operators to `traits-deep`; `Send` and `Sync` to `concurrency` |
| `idioms` | keep the id, split, version 2 | newtypes and exhaustive `match` stay; the other patterns to `idioms-deep` |
| `testing` | keep the id, split, move earlier, version 2 | tools, workspaces and dependency checks to `tooling` |
| `errors` | keep the id, split, move earlier, version 2 | cause chains and the two crates to `errors-deep` |
| `ecosystem` | keep the id, stays core | takes the command line from the planned `cli`; logging in `service` |
| `concurrency` | keep the id, stays core | `service` builds on its tasks and cancellation |
| `backend` | keep the id, split, version 2 | routes and JSON to `web-first`; gRPC to `api-contract`; books become readings |
| `service` | keep the id, split, version 2 | the image to `container`; tickets become readings |
| `capstone` | keep the id | "see Production service" becomes optional advice |

No block is renamed, so no alias is needed: an alias is for one block with a new name, and a split has no single
successor. Progress stays on the old id, and the new parts start as not done. A moved heading leaves a one-line link in
the old text, so a link to it still helps. One rule changes: "blocks stand alone" stays true for files, but a core text
may name the previous program ("last time the report came from a file").

## Format change

Two optional keys on a block in `course.yaml`. The format stays `course/1`; a course without the keys means the same as
today, and a tool that does not know them can ignore them.

```yaml
- id: concurrency
  importance: optional
  needed_by:
    - block: service
      when:
        uk: "Сервіс отримує фонове завдання, або один запит блокує інші."
        en: "The service gets a background job, or one request blocks the others."
```

- `importance`: `core` or `optional`. The default is `core`.
- `needed_by`: a list of `block` (an id in the same course) and `when` (one sentence per language). It is a hint for the
  reader, **not** an order: `requires` alone says what must come first.

Rejected: a new `kind` (an optional block is still a lesson or a practice), a tag (nothing would check it), and marks on
paths (every path would repeat the reasons).

### What the check does

Errors:

1. `importance` is not one of the two words.
2. An optional block has no `needed_by`, or a core block has one.
3. A `needed_by` block is unknown or listed twice, or `when` lacks a language of the course.
4. A core block requires an optional one.
5. The optional block cannot be opened at the named moment: it requires a core block that is neither the named block nor
   one of its direct or indirect requirements.
6. A path puts a block before one it requires, when both are in the path. This rule is not in the tool today, although
   user story US-2 expects it.

Warning: a path contains a block but not something it requires. `needed_by` takes no part in the search for cycles.
Blocks that come from another course keep their own marks; rule 4 applies to them too.

### What the site and the tree do

- `tree.json` gets `importance` and `needed_by` on each node, as additions. The step number still comes from `requires`.
- An optional box has a dashed edge **and** the word "optional", so it does not depend on colour. A dashed line, separate
  from the solid ones, leads to the block that makes it useful.
- The list, which works without the drawing, says "Optional. Open it when: ..." with a link to that block.
- The count is split: "core 4 of 14, optional 1". An optional block never holds back the end of a path that does not
  list it.
- The page of a core block gets its "Go deeper" list from the marks, so nobody keeps it by hand. The study pack of a
  block names the same list with the reasons.

Tests: one small course per error above, one course without the keys whose output does not change, and the tree page
checked with the keyboard and without scripts.

## Build plan

Each slice lands alone, in Ukrainian and English, with the gate green and nothing lost from the course.

| Slice | Contents | Done when |
| --- | --- | --- |
| 1 | `intro`, `basics`, `ownership` in the new shape; `ownership-deep` takes the moved text | see below |
| 2 | adopt the course tool that knows `importance` and `needed_by`; repair any path order it refuses | the new check passes and the tree is unchanged |
| 3 | `errors`, `errors-deep`, `web-first`; path `quick-start` | a new learner sends a reading with `curl` in block 5 |
| 4 | `testing`, `tooling`; path order of `standard` changes | the library has tests and two programs could use it |
| 5 | `traits`, `traits-deep`, `idioms`, `idioms-deep`; path `no-web` | `no-web` runs from start to end |
| 6 | `backend`, `ecosystem` | sending the same reading twice is tested |
| 7 | `service`, `concurrency` | settings, limits and shutdown are tested |
| 8 | `auth`, `container`, `release`, `capstone`; path `full-service` | the image starts and answers its health check |

A block is marked optional in the slice that removes the last core block requiring it, or rule 4 would refuse it:
`errors-deep` in slice 3, `ownership-deep` in slice 5.

Slices 4 and 5 can run at the same time after slice 3. If the first learners need much longer than the guess, stop after
slice 3 and correct the shape before writing more.

### Slice 1 in detail

It builds on the real prerequisites, hints and self-check for `ownership` that landed on 2026-12-24, and does not need the
format change.

- **`intro`.** Step 1: print the difference of two fixed numbers. Step 2: a function `used(before, after)`. Step 3: read
  the two numbers from the arguments with `match`. Break it: swap the numbers; unsigned subtraction stops the program,
  so the function returns `Option`. Your turn: minutes between two times; change from a payment.
- **`basics`.** Step 1: a `Reading` with a day and a value. Step 2: a `Vec` and a loop over neighbours. Step 3: parse
  lines of a file. Step 4: an enum for an ordinary reading and a replaced meter. Break it: leave one variant out of
  `match`. Your turn: a small table of race results.
- **`ownership`.** Step 1: `add` pushes a reading. Step 2: compare with the last one first. Break it: keep the reference
  to the last reading, push, then print it; the compiler answers E0502. A drawing shows the list moving to a larger place
  in memory while the reference points to the old one. Step 3: save the file. Step 4: remove one `clone()` and say what it
  cost. Your turn: today's exercises `append_total` and `trim_zeros`, and new ones on another subject.
- **`ownership-deep`.** Today's sections and exercises that leave `ownership`, unchanged where possible. Until their own
  slices land, `traits` requires it, and the path `standard` lists it directly after `ownership`.

Done when:

- the three programs run with the commands in their texts, using only the standard library;
- every example has a test, and the exercises pass against the private reference solutions;
- each block has a self-check and graded hints in both languages;
- no topic of the old `ownership` text is missing from the two new ones;
- one real learner has done the three blocks. Record the time per block, each compiler error in blocks 1 and 2, and the
  exercises that needed help. This can happen after landing, before slice 3 starts.

## Not decided here

- The project's final name, and whether the learner's own copy lives in this repo or in a new one. The default is a new
  folder outside the course, so `git pull` never meets the learner's changes.
- Hours, until they are measured.

## Sources

How each one was read is said under "What the evidence says".

1. Chen, Yang, "Revisiting the effects of project-based learning", 2019, as reported beside Zhang and Ma 2023:
   <https://pmc.ncbi.nlm.nih.gov/articles/PMC10411581/>
2. Kirschner, Sweller, Clark, "Why Minimal Guidance During Instruction Does Not Work", 2006:
   <https://caseresources.hsph.harvard.edu/resource/why-minimal-guidance-during-instruction-does-not-work>
3. Salden et al., 2010, adaptive fading of worked examples: <https://link.springer.com/doi/10.1007/s11251-009-9107-8>;
   overview: <https://en.wikipedia.org/wiki/Expertise_reversal_effect>
4. Sentance, Waite, Kallia, "Teaching computer programming with PRIMM", 2019:
   <https://qmro.qmul.ac.uk/xmlui/handle/123456789/57800>
5. Bisra et al., "Inducing Self-Explanation: a Meta-Analysis", 2018: <https://doi.org/10.1007/s10648-018-9434-x>
6. Sinha, Kapur, "When Problem Solving Followed by Instruction Works", 2021:
   <https://ouci.dntb.gov.ua/works/4KnMgZq7>
7. Crichton, Gray, Krishnamurthi, "A Grounded Conceptual Model for Ownership Types in Rust", 2023:
   <https://arxiv.org/abs/2309.04134>
8. Lionelle et al., spiral design of a first course, 2022: <https://par.nsf.gov/biblio/10352318>; thesis:
   <https://mountainscholar.org/items/64706ed1-f172-4f24-bc4f-6a2e651d4e48>
9. The Rust Programming Language, introduction: <https://doc.rust-lang.org/book/ch00-00-introduction.html>
10. Comprehensive Rust, course structure:
    <https://google.github.io/comprehensive-rust/running-the-course/course-structure.html>
11. 100 Exercises To Learn Rust: <https://github.com/mainmatter/100-exercises-to-learn-rust>
12. Rust blog, "The many journeys of learning Rust", 2026-06-25:
    <https://blog.rust-lang.org/2026/06/25/vision-doc-journeys-to-learning-rust/>
13. Microsoft Rust training, avoiding excessive clone:
    <https://microsoft.github.io/RustTraining/c-cpp-book/ch17-1-avoiding-excessive-clone.html>
