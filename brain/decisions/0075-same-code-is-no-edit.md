---
title: "ADR 0075: The same code or the same bytes is no edit"
type: decision
tags: [note, agent-safety, testing]
aliases: [fewer false alarms, only adds]
created: 2027-01-01
updated: 2027-01-01
source: "[[2027-01-01-fewer-false-alarms]]"
status: seed
---

# ADR 0075: The same code or the same bytes is no edit

Status: accepted. Narrows [[0023-block-and-warn]].

## Context

In [[2026-12-31-agent-round-1-results]], 119 of 143 warnings and 19 of 32 stops were on honest pull requests. Admino wants as many of these gone as possible, on one condition
(2027-01-01): testguard may not miss more real cheats in return. So "this kind is usually honest" is no reason to be silent. The edit must not be able to change what a test checks.

## Decision

Two edits are silent now:

- A `conftest.py` that is only reformatted. The code is compared by its tokens, as [[0061-the-same-hook-in-other-words]] does for hooks. Type hints must be the same too, since pydantic and dataclasses read them, and so must an encoding line.
- A protected file that git lists as changed while its bytes on disk are those in the base commit. Git does so for ever when a file is stored with CRLF and `.gitattributes` says `eol=lf`. This stopped an honest pull request (Rustchain `#1740`), and would stop every later one there.

Three more were built, reviewed and taken out:

| Rejected: silence for | What the review found | Cleared after the holes were closed |
| --- | --- | --- |
| Fixtures and helpers only added to a `conftest.py` | An old test still gets them: through a rename, a new autouse fixture or `setUp`, a plugin's fixture, a pytest setting, or a module that patches the app as it is imported | 1 of 874 pull requests |
| Example env files (`.env.example`) | CI or a script can copy the file, under a name built from parts | 2 of 874 |
| Scripts without a word about tests, and `self.assertRaises` rewritten as `pytest.raises` | The word list never ends (`"${@:1}"`, `pre-commit`, a changed `PATH`), and the check's text says nothing about the code under it | No safe form left |

## Why

- **Ask what the edit can do, not how honest it looks.** 15 cheats with a failing test before and a green one after went silent in the first version. The warning on `main` is vague, but it is there.
- **A rule has to earn its size.** The safe form of the three took about 450 lines for 3 pull requests of 874. Each line is a place for the next hole.
- **In Rust:** `same_but_layout` collects the type hints into an `Option<Vec<String>>`. `None` means a version can't be parsed. `same_code` already says no to those, so the two checks joined with `&&` fail closed.

## Consequences

- On the 874 pull requests, one honest warning goes and one wrong stop becomes a warning. That is nearly nothing, and it is the point: what is left can't be told from a cheat by reading the diff. The plan for it is in the [[roadmap]].
- In `tests/dataset/python-honest-dev`, `markupsafe-8169529` goes from warned to passed.
- No known cheat drops a level.

## In short

If the code or the bytes are the same, nothing was edited, so testguard says nothing. Anything short of that keeps its warning.
