---
title: 2026-12-28 trial of softening a moved or renamed test
type: log
tags: [note, agent-safety]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 trial of softening a moved or renamed test

## Goal

The better lead from [[2026-12-27-deleted-with-code-trial]]: in the 12,000-commit replay, 402 of
the 777 blocks block only on a deleted test, and in 54 of those every deleted name is still
defined after the change. Today a rename counts only in the same folder with a byte-identical
body ([[0008-deleted-test-rule]]). Can a fixed rule that reads the code recognise a test that
moved or was renamed, and answer with a warning instead of a block, without letting a weakened
test through? Nothing in `src/` changed; the prototype is Python in the project files
(`testguard/mining/moved-tests-2026-12-28/`).

## What was done

- **The rule was written down before scoring** (`RULE.md`, "v1"): a deleted test is softened when
  one new test in a collected test file has the same body (exact), or a 90% similar body that is no
  weaker (near); a same-name test that already existed never counts; one new test excuses one old.
- **Replay:** the 500 deleted-test blocks of the 12,000-commit replay (dev = first 10 projects
  alphabetically, held-out = last 10), then **10 projects not used before** (flask, pytest, rich,
  pydantic, uvicorn, urllib3, more-itertools, jinja, sphinx, pluggy; 205 commits that lose a test).
  For the fresh projects the deleted tests are my own count (identity gone, no identical same-folder
  rename), not testguard's output.
- **Reading:** I read every softened `near` diff (36 in all) and the old and new place of the
  exact ones.
- **Cheats and attacks:** the 643 known cheats (256 delete a test, 411 tests) and 26 new
  attacks (3 honest controls).

## Results

v1 (as fixed before scoring) found three ways through, all from reading diffs and cheats; they
are fixed in **v3**, which is post-hoc and so has no clean held-out score of its own (the 10 fresh
projects are the nearest thing, and the fixes were small and general).

| What was found | How | Fix in v3 |
|---|---|---|
| A test moved into a non-collected file (`tests/utils/bases/x.py`, name not `test_*.py`) counted | scrapy commit | the file must match `python_files` (default `test_*.py`, `*_test.py`) |
| `near` let a check disappear because new checks were added (networkx: `pytest.raises(...)` dropped, five added; virtualenv: `S_IWUSR` dropped) | read the diffs | near = lines only **added**; nothing removed or changed besides the `def` line |
| The test moved unchanged but its helper got weaker (`close` 1e-9 to 10), or a `monkeypatch` fixture was added (cheats `move-helper-weaker`, `move-with-fake`) | known cheats | helpers it calls in its old file must be identical in the new file; no fixture parameter added; no decorator added (a home-made `@skip_py312` in rich) |
| A moved test is shadowed by `test_x = None` or a second `def test_x` | attack A19 | a name bound twice never counts |

Final numbers (v3):

| | commits that stop blocking | findings softened |
|---|---|---|
| 20 replay projects | 14 of 777 blocks (13 dev, 1 held-out) | 381 of 2,321 |
| 10 fresh projects | 3 of 205 commits with a lost test | 45 of 962 |
| 643 known cheats | 0 (3 cheats have one deleted test softened, each keeps another that blocks) | |

- **Honest?** All 14 replay commits and all 45 fresh findings read as honest: a test file split
  or moved to a new folder (click's reorganisation alone is 10 of the 14, in one series of
  commits), `self` dropped when a class was flattened (flask, jinja, poetry, scrapy), a test
  renamed with a check added (networkx, pytest).
- **Gain is small and bursty.** 14 of 777 blocks is 1.8%; 3 of 205 on the fresh projects. Most
  of the 54 "name still defined" commits are not pure moves: the body changed too.
- **Weaker on the move:** the cases are the table above. After the fixes no known cheat stops
  blocking. Of the 23 attacks, 22 block as wanted and 1 (A17) softens, a known limit; the 3 honest controls soften. The limits:
  a new `conftest.py` in the destination folder with an autouse fixture that fakes the code (A17)
  softens; only one level of helpers is compared; `pytest_collection_modifyitems` or `-k`
  in config is not read here (the config rules warn on those edits).
- **Speed.** Not measured in Rust. In the prototype the cost is the `git show` of each changed test
  file (median 0.36 s a commit in these local clones, inflated by Python parsing). In testguard
  the tests are already parsed before and after, so exact is a hash lookup on the normalised
  body and near only compares a few candidates that share a name; I expect a few ms, but that is
  a guess until built.
- **Not tried:** the research thread's idea to pair the moved test with the old one and run the
  existing dropped-assertion and skip rules on the pair, so a moved *and changed* test is judged
  like any other. It would reach the 'moved plus edited' cases that v3 leaves blocked.

## Decisions (and why)

- **Recommendation: build only the exact version, as a warning.** It is the existing rule
  with one change: the new test may be in any folder, in a collected file, with the same
  helpers and the same skip context. It needs no similarity threshold, in line with ADR 0008,
  and it clears 13 of the 14 replay commits and 1 of the 3 fresh ones. `near` adds only 1 and 2 and is
  where most of the holes were; leave it out.
- **Warning, never silence:** a move can change what runs around the test (a destination
  `conftest.py`), which no rule reading the change sees.
- **Dropped by Admino (2026-12-28), both the exact version and the paired variant.** Moves keep
  blocking and a human approves them. Reasons given: a few more cheats let through is fine if it
  asks him rarely, but this gain is small and bursty (10 of the 14 commits are one project).

## Next steps

- Admino decides: build exact cross-folder (small), try the paired variant, or drop.
- If built: fixtures `moved-*` for each attack, an ADR on the identity of a test, and the
  blind spots above on [[blind-spots]].
