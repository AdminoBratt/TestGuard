# CLAUDE.md

Read this first in every session. It is the shortcut to the full picture.

## Who and what

- Owner: Admino. Explain jargon plainly, with an everyday analogy the first time a term comes up.
  Their full working style is below (imported from the brain) and applies to every session.
- This repo is **testguard**: a fast, deterministic Rust CLI that stops AI coding agents from making tests pass by weakening the tests.
  - What we're building toward (north star): [brain/maps/product-vision.md](brain/maps/product-vision.md).
  - The plan and milestone status: [brain/maps/roadmap.md](brain/maps/roadmap.md) (single source of truth).
  - Current status and decisions: [brain/maps/project-hub.md](brain/maps/project-hub.md).
  - How the parts fit together: [brain/maps/architecture.md](brain/maps/architecture.md).
- Plan work backward from the outcome and pick the most efficient path. Every task must trace
  back to a capability on the product vision; if it doesn't, ask why we're doing it.

### Hard rules for testguard

- **No LLM, no network inside testguard.** It must stay deterministic: same diff in, same verdict out.
- **Never weaken this repo's own tests to get green**, the exact thing testguard exists to
  catch: no deleting tests or fixtures, no removing assertions, no skips, no rewriting an
  `expected.txt` to match wrong output. Fix the code. If a fixture's expectation is truly
  wrong, say so in the PR and let the reviewer judge.
- **Fail closed** ([ADR 0001](brain/decisions/0001-fail-closed.md)). Never add a path where an
  error lets a change pass.
- **The agent never approves.** Never run `testguard approve`, never write to the approval
  store, never edit hook config to loosen the guard.
- **Out of scope:** GUI, general linting, sandboxing. Ask before starting anything there.
- **Simple, idiomatic Rust.** The owner is new to Rust (strong in Go and C#). Prefer owned
  types and `?` over clever lifetimes, generics or macros. No traits, workspaces, daemons or
  plugin systems until a real second user exists. Language knowledge goes in `queries/*.scm`.
- **The hook config example lives in the README**, since users need it, not only in `.claude/`.

### How a ticket runs

- One ticket per branch and PR. Invoke the ponytail skill on every code-changing ticket and
  say so in the PR (`Ponytail applied: ...`); clean up what the change made obsolete
  (`Cleanup: ...`).
- Every new rule gets fixtures: `tests/fixtures/<case>/{before,after,expected.txt}`.
- **Blind spots are logged the moment they're found**, on
  [brain/maps/blind-spots.md](brain/maps/blind-spots.md), in the same PR as the work that
  found them. If a fix opens no new blind spot or false block, apply it in that PR (with a
  fixture) and move the row to "Fixed". If every fix has a trade-off, don't apply it: write the
  fix and its trade-off on the same page. A `shortcut:` comment for a blind spot points there.
- **Update the vault in the same PR as the code**, using the obsidian skills
  (`obsidian:obsidian-markdown` and friends, from obsidianmd/obsidian-skills) and the
  `/brain-*` commands:
  - a new ADR in `brain/decisions/` for each architecture choice, including why a Rust
    construct was chosen, with an "In an interview" section;
  - a page in `brain/cheating-diffs/` for each real cheating case, plus its case folder in
    `tests/dataset/cheating/` (scored by `testguard eval`, ADR 0016).
- `brain/private/` and `brain/.obsidian/` never go to git.

## How Admino likes to work

@brain/maps/working-preferences.md

## The second brain (`brain/`)

`brain/` is the owner's knowledge base and the project's memory: notes on books and articles,
wiki pages for ideas, maps by domain, and dated work logs. It is an Obsidian vault of plain Markdown.

**Before creating or editing anything in `brain/`, read [brain/CONVENTIONS.md](brain/CONVENTIONS.md).**
It is the single source of truth for the rules. In short:

- **Folders:** `inbox/` quick captures, `sources/books/`, `sources/articles/`, `wiki/` one idea
  per page, `maps/` hubs per domain, `logs/` dated session logs (`YYYY-MM-DD-topic.md`),
  `templates/` to copy from. Start from [brain/index.md](brain/index.md).
- **Tags:** lowercase kebab-case. Exactly one content-type tag (`mental-model`, `framework`,
  `note`, `guide`) plus 1–3 domain tags. New domain tags are fine, but list them in `brain/index.md`.
- **Wiki page sections:** one-line definition (bold, under the title), Core idea, Key principles,
  Examples, Connections, Source.
- **Frontmatter:** YAML on every page: `title, type, tags, aliases, created, updated, source, status`.
- **Links:** `[[file-name]]` wikilinks. 2–5 selective links per wiki page, each with a reason;
  link the first mention only; no orphan pages; link to pages that exist.

After editing `brain/`, run `python scripts/check_brain.py` and fix what it reports.

Slash commands for the brain live in `.claude/commands/`: `/brain-ingest`, `/brain-ask`,
`/brain-lint`, `/brain-log`. Full source texts go in `brain/sources/raw/` (never pushed).
The owner browses the brain in Obsidian with `brain/` as the vault; setup is in
[docs/SECOND_BRAIN.md](docs/SECOND_BRAIN.md). `brain/.obsidian/` is local only (gitignored); the
shared starter settings are in `docs/obsidian/`. Don't edit either unless asked.

## Standing rule: the brain fills itself

Do this at the end of **every** work session on this repo, without being asked. The brain
should grow as a byproduct of the work, so the owner never has to maintain it by hand.

1. **Log it.** Write or update `brain/logs/YYYY-MM-DD-<topic>.md` from the log template (goal,
   what was done, decisions and why, next steps) and add it under "Recent logs" in
   `brain/index.md`. `/brain-log` does this.
2. **Update the roadmap**, [brain/maps/roadmap.md](brain/maps/roadmap.md), whenever a milestone
   moves: its row in the Status table (status and next action), "Current focus" and "Blocked
   on", and any plan detail the work proved wrong. Don't copy milestone status anywhere else.
3. **Update the project hub**, [brain/maps/project-hub.md](brain/maps/project-hub.md):
   current focus, a line under "Key decisions" for each decision (linking the log), open
   questions added or closed, and the log under "Logs".
4. **Update the architecture page**, [brain/maps/architecture.md](brain/maps/architecture.md),
   in the same commit as any change that adds, removes, renames or rewires a component (a
   folder, service, data flow or safety boundary): the diagram, the parts table, the boundaries
   and the run flow. A test fails if a top-level folder is missing from it.
5. **Update the product vision**, [brain/maps/product-vision.md](brain/maps/product-vision.md),
   when a capability's "Today" column changes or the owner changes what the end product is.
6. **Update every wiki page a decision touched**: change what's now wrong, add new examples
   from the work, bump `updated:`. If the work used an idea with no page yet, write one or add
   it to "Pages to write" in `brain/index.md`.
7. **Update the working preferences**, [brain/maps/working-preferences.md](brain/maps/working-preferences.md),
   when the owner states or shows a new lasting preference: add it under the right heading with
   today's date, or change the old line if it was replaced. One-off requests don't count.
8. Run `python scripts/check_brain.py` and fix what it reports. Commit the brain changes with
   the rest of the work.

Dated logs are history and stay as written; pages about the present (hub, roadmap, vision,
architecture) get corrected when a decision changes.

Also: when the owner shares a book, article or idea, file it with `/brain-ingest`. When they
share a **dataset**, evaluate it and write a dataset card in `brain/sources/datasets/` from
`brain/templates/dataset.md`, add it to the catalog in `brain/maps/datasets.md` with its
verdict, and tell them the verdict and why (judge it by the questions at the top of that
catalog). Raw data stays in the project's data folder, never in the brain or on GitHub. If you
learn a lasting fact about the project, put it in the brain, not only in chat.

## Pull requests

Work ships as small pull requests that a **separate reviewer agent** checks and merges. The
owner does not review or merge, and the builder never merges its own work.

- **The builder** (the session doing the work) uses ponytail, cleans up whatever the change made
  obsolete in the same PR, and opens the PR. Every PR description needs a `Ponytail applied: ...`
  line and a `Cleanup: ...` line (what was removed, or "nothing made obsolete"); the `pr-rules`
  check fails without them.
- **The reviewer** is a second Claude session started for review only. It runs `/code-review` on
  the PR, has any real problems fixed, and when the review is clean and CI is green it lands
  the PR as a squash merge. GitHub won't turn on auto-merge for a PR that is already mergeable,
  so the reviewer then squash-merges it directly; it uses auto-merge
  (`gh pr merge --auto --squash`) only while checks are still running.
- **CI is the gate** (`.github/workflows/`): `tests` (cargo fmt, clippy and test,
  plus pytest for the brain checker and the leftovers check), `pr-rules`, and `security-scans`. Tests fail on stray TODO/FIXME/XXX/HACK
  markers in code and on `shortcut:` comments not in the form `shortcut: <the limit>, <when to upgrade>`.
- **testguard checks its own PRs** (`.github/workflows/testguard.yml`, the action pinned
  to a merged commit). A PR that edits a protected file here (a workflow, `.claude/settings*.json`,
  `testguard.toml`) fails it until Admino comments `testguard approve <code>` on the PR. Agents
  never post that comment, even though they post as his account ([blind spots](brain/maps/blind-spots.md)): ask him.

## Commands

```bash
cargo test                       # the Rust crate and the fixture suite
cargo clippy --all-targets -- -D warnings
python -m pytest -q              # tests (includes the brain checker and the leftovers check)
python scripts/check_brain.py    # check brain/ against its conventions
cargo run --release -- eval tests/dataset   # score testguard on the eval dataset
python scripts/hook_time.py target/release/testguard <cache-dir>   # hook time on full repos
```
