# CLAUDE.md

Read this first in every session. It is the shortcut to the full picture.

## Who and what

- Owner: Admino. How he likes to work is imported below and applies to every session.
- This repo is **testguard**: a fast, deterministic Rust CLI that stops AI coding agents from
  making tests pass by weakening the tests. North star:
  [brain/maps/product-vision.md](brain/maps/product-vision.md). Plan and milestone status (single
  source of truth): [brain/maps/roadmap.md](brain/maps/roadmap.md). Current focus and open
  questions: [brain/maps/project-hub.md](brain/maps/project-hub.md). How the parts fit:
  [brain/maps/architecture.md](brain/maps/architecture.md).
- Every task must trace back to a capability on the product vision; if it doesn't, ask why
  we're doing it.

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
- **Simple, idiomatic Rust.** Prefer owned types and `?` over clever lifetimes, generics or
  macros. No traits, workspaces, daemons or plugin systems until a real second user exists.
  Language knowledge goes in `queries/*.scm`.
- **The hook config example lives in the README**, since users need it, not only in `.claude/`.

### How a ticket runs

- One ticket per branch and PR. Invoke the ponytail skill on every code-changing ticket. The PR
  description needs a `Ponytail applied: ...` line and a `Cleanup: ...` line (what the change
  made obsolete and was removed, or "nothing made obsolete"); the `pr-rules` check fails without them.
- **Every rule change follows [brain/maps/rule-promotion.md](brain/maps/rule-promotion.md):** tested on examples it wasn't tuned on (an `Unseen:` line in the PR description), and a new rule starts silent or warn and blocks only once its false alarms are 10% or lower.
- Every new rule gets fixtures: `tests/fixtures/<case>/{before,after,expected.txt}`.
- **Blind spots** go on [brain/maps/blind-spots.md](brain/maps/blind-spots.md) in the same PR as
  the work that found them. A fix with no new blind spot or false block is applied in that PR
  (with a fixture) and the row deleted; otherwise the fix and its trade-off are written there.
  A `shortcut:` comment for a blind spot points there.
- **The vault is updated in the same PR**, using the obsidian skills (`obsidian:obsidian-markdown`
  and friends) and the `/brain-*` commands: a new ADR in `brain/decisions/` for each
  architecture choice, including why a Rust construct was chosen, with an "In short"
  section; a page in `brain/cheating-diffs/` for each real cheating case, plus its case folder
  in `tests/dataset-python/cheating/` (scored by `testguard eval`, ADR 0016).
- `brain/private/` and `brain/.obsidian/` never go to git.

## How Admino likes to work

@brain/maps/working-preferences.md

## The second brain (`brain/`)

`brain/` is the project's memory (plans, ADRs, cheating cases, dataset cards, dated logs), an
Obsidian vault of plain Markdown. Start from [brain/index.md](brain/index.md). **Before creating
or editing anything in `brain/`, read [brain/CONVENTIONS.md](brain/CONVENTIONS.md)**, the only
rulebook (folders, tags, frontmatter, links). After editing, run `python scripts/check_brain.py`
and fix what it reports. The owner's Obsidian setup is in [docs/SECOND_BRAIN.md](docs/SECOND_BRAIN.md);
don't edit `brain/.obsidian/` or `docs/obsidian/` unless asked.

## Standing rule: the brain fills itself

At the end of **every** work session, without being asked, in the same commit as the work
(`/brain-log` does most of it):

1. **Log it** in `brain/logs/YYYY-MM-DD-<topic>.md` from the log template (goal, what was done,
   decisions and why, next steps), listed under "Recent logs" in `brain/index.md`.
2. **Roadmap**, when a milestone moves: its Status row, "Current focus", "Blocked on", and any
   plan detail the work proved wrong. Milestone status lives nowhere else.
3. **Project hub**: current focus and open questions. Decisions live in ADRs and logs.
4. **Architecture page**, in the same commit as any change that adds, removes, renames or
   rewires a component (folder, service, data flow or safety boundary): diagram, parts table,
   boundaries, run flow. A test fails if a top-level folder is missing from it.
5. **Product vision**, when a capability's "Today" column or the end product changes.
6. **Working preferences**, when the owner states or shows a new lasting preference (not a
   one-off): add it under the right heading with today's date, or change the line it replaces.
7. Run `python scripts/check_brain.py` and fix what it reports.

Dated logs are history and stay as written; pages about the present get corrected.

When the owner shares a **dataset**, write a card in `brain/sources/datasets/` from
`brain/templates/dataset.md`, add it with its verdict to `brain/maps/datasets.md` (judged by the
questions at its top), and tell him the verdict and why. Raw data stays in the project's data
folder, never in the brain or on GitHub. Lasting facts go in the brain, not only in chat.

## Pull requests

Small PRs, checked and merged by a **separate reviewer agent**. The owner doesn't review or
merge, and the builder never merges its own work.

- **The reviewer** is a second Claude session for review only. It runs `/code-review`, has real
  problems fixed, and when the review is clean and CI is green squash-merges the PR directly
  (`gh pr merge --auto --squash` only while checks still run: GitHub won't turn on auto-merge
  for a PR that is already mergeable).
- **CI is the gate** (`.github/workflows/`): `tests` (cargo fmt, clippy and test, plus pytest for
  the brain checker and the leftovers check), `pr-rules`, and `security-scans`. Tests fail on
  stray TODO/FIXME/XXX/HACK markers in code and on `shortcut:` comments not in the form
  `shortcut: <the limit>, <when to upgrade>`.
- **testguard checks its own PRs** (`.github/workflows/testguard.yml`, the action pinned to a
  merged commit). A PR that edits a protected file (a workflow, `.claude/settings*.json`,
  `testguard.toml`) fails it until Admino comments `testguard approve <code>` on the PR. Agents
  never post that comment ([blind spots](brain/maps/blind-spots.md)): ask him.

## Commands

```bash
cargo test                       # the Rust crate and the fixture suite
cargo clippy --all-targets -- -D warnings
python -m pytest -q              # tests (includes the brain checker and the leftovers check)
python scripts/check_brain.py    # check brain/ against its conventions
cargo run --release -- eval tests/dataset-python   # score testguard on the eval dataset
python scripts/hook_time.py target/release/testguard <cache-dir>   # hook time on full repos
```
