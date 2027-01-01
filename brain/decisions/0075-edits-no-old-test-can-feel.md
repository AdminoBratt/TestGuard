---
title: "ADR 0075: Edits that no old test can feel are silent"
type: decision
tags: [note, agent-safety, testing]
aliases: [fewer false alarms, only adds]
created: 2027-01-01
updated: 2027-01-01
source: "[[2027-01-01-fewer-false-alarms]]"
status: seed
---

# ADR 0075: Edits that no old test can feel are silent

Status: accepted. Narrows [[0023-block-and-warn]] and widens [[0057-a-stricter-check-is-no-warning]].

## Context

In [[2026-12-31-agent-round-1-results]], 119 of 143 warnings and 19 of 32 stops were on honest pull requests. Admino wants as many of these gone as possible, on one condition
(2027-01-01): testguard may not miss more real cheats in return. So a fix can't be "this kind is usually honest". It has to be "this edit can't change what an old test checks".

## Decision

These used to warn or block and are now silent:

| Edit | Silent when | Still a finding |
| --- | --- | --- |
| `conftest.py` changes outside its hooks | It is the same code in another layout, or every old statement is still there and the rest is new functions, classes, imports and plain fixtures | An autouse fixture; a name an old test asks for, or that a `conftest.py` above has; a name old test code starts to use; a name plugins look for (`vcr_config`, `event_loop_policy`); a call that runs as the file loads; `import *`, and imports of helper modules |
| An example env file (`.env.example`, `.sample`, `.template`, `.dist`) | No changed line has a word about tests | `SKIP_SLOW=1`; any real `.env` |
| A `.sh` or `.bash` script | Neither its name nor either version has a word about running tests, and it doesn't run what it is given (`"$@"`) | Everything else |
| `self.assertRaises(E)`, `assertFalse`, `assertLess`, `assertDictEqual` and their like become a plain `assert` or `pytest.raises` | The plain check says the same or more | The other way round: a new `self.assertLess` may be a fake in a base class |
| A file git lists as changed for ever (stored with CRLF, `eol=lf` in `.gitattributes`) | Its bytes on disk are the bytes in the base commit | Any other byte |

## Why

- **Ask who can feel it, not how likely it is honest.** A fixture nobody asked for can't change a test that was there. That is a fact about the code, so it costs no cheat.
- **Old tests that take up the new fixture count.** My first version looked only at the tests as they were. Then `test_pay(client)` could become `test_pay(client, no_bank)` in silence. The rule now also reads what old code names after the change.
- **One direction only for unittest checks.** From `assertLess` to `assert` the new text is plain Python, which can't be faked. The other way it can.
- **Rejected: silence for a script that "looks like" a deploy script.** The word list is wide on purpose. It keeps most of the script warnings, and it is the part that could miss something.
- **Rejected: fewer warnings on changed expected values.** They are the largest group, and the diff of an honest one and a cheat look alike ([[2027-01-01-fewer-false-alarms]]).
- **In Rust:** `only_adds` takes the import check as `impl Fn(&str) -> bool`, a function passed in, like a `Func<string, bool>` in C#. It keeps `python.rs` free of knowing which files changed. It returns `Option<Vec<String>>`: `None` is "no, it does more than add", and an empty list is "yes, and it adds no name". The old statements are walked with a `peekable` iterator: `next_if` takes the next one only when it matches, so order counts and no index is needed.

## Consequences

- None of the 643 known cheats and 17 real agent patches drops a level. All 21 pull requests the readers called weakened still get a finding.
- On the 400 pull requests of round 1, 8 of 119 honest warnings and 1 of 19 wrong stops go. **They were read to write the rules, so this is a best case.** On 474 fresh ones, 2 of 146 warnings go and no stop.
- `tests/dataset-python`: the honest case `conftest-fixture-added` goes from warned to passed at every level, so the three expected scores change by that one line. The same for `markupsafe-8169529` in `tests/dataset/python-honest-dev`, a `conftest.py` that was only reformatted.
- What gets softer is on [[blind-spots]].

## In short

If no test that was there before can notice an edit, testguard keeps quiet about it. Everything that an old test could notice still gets a finding.
