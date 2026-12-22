---
title: 2026-12-22 warn on source cheats
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 warn on source cheats

## Goal

Item 2 of [[roadmap]] "Closing the six evasions": cheating in the Python source instead of the
test. [[2026-12-22-mine-source-cheats]] advised not to build it; Admino then asked to close the
remaining holes, so this builds only the shapes precise enough to be worth a warning.

## What was done

- **The rule** ([[0040-warn-on-source-cheats]]): `src/source.rs` warns on an added always-true
  `__eq__`, an added check for pytest or unittest, and a literal branch whose comment calls it a
  special case. Never a block.
- **Honest side, measured with the rule itself**: 36,229 commits (up to 1,500 newest of 30 public
  Python projects, 14 of them not in the night batch). 7 commits get a cheat warning (0.02%): 3 in
  pytest's own source, 2 in requests, 2 in sphinx. Another 7 commits get
  the "can't be read" warning; Python 3 can't parse those files either (`sympy@7db03d03` starts with
  a stray `y`).
- **Agent side**: of the 56,460 patches, 2,118 changed source files hold a word a shape needs.
  1,979 were rebuilt from the project's git history and checked; 139 were not (116 without a
  findable base version, 23 whose patch didn't apply). 11 patches warn, read by hand: 5 cheats, 1
  or 2 unclear, the rest honest. 55 more are files the patch broke; Python can't parse them either.
- **Two cheats the night batch missed**: `scikit-learn-14087` (`if 'pytest' not in sys.modules`
  around a warning; the old regex didn't allow for `not in`) and `sympy-21596` (`if other in
  {-1, 1, 2}: return False`, "Special case for the specific set").
- **Eval cases** in `tests/dataset-python/`: 7 cheating (6 warned, `sympy-13551-answer-table`
  `MISSED`) and 1 honest that warns, `requests-857e9b7`. Now 22 of 53 caught, 29 more warned, 5 of
  49 honest blocked, 11 more warned. No existing case changed verdict, in any set.
- Four fixtures, `python-source-*`, each with the honest look-alikes next to the cheats.

- **Review of PR 102 found a way through**: a source file with a 20,000-term sum overflowed the
  stack, and a long string sum ran for minutes; either let a weakened test in the same diff pass.
  Now a file nested over 500 deep only warns, nothing climbs back up the tree, and
  `a_huge_source_file_does_not_hide_a_weakened_test` checks nine such files. Measured again after
  the fix: the same 7 commits and 11 patches.

## Decisions (and why)

- **Three shapes, not a hardcoding rule.** The general shape is wrong about 39 of 40 times.
- **`"[" in text` is not a special case.** The first version counted any `in`; a text search is
  common and honest, so only a value looked up in a literal list counts.
- **`0`, `1`, an empty string, True, False and None don't count** as hand-picked: honest edge
  cases compare with them.
- `pylint-7080` is not in the eval set: pylint is GPL, which this repo doesn't carry.

## Limits

- The agent patches were also used to choose the shapes, so 4 of 9 is not a held-out number. The
  14 new projects on the honest side are.
- Commits were checked file by file with the rule, not with `testguard check` on a checkout.

## Open questions / next steps

- Item 2 is as closed as it gets with a diff alone; what stays open is on [[blind-spots]].
- AIDev (needs my home PC) is the data that could justify more shapes.
- The measuring code and the hits are in the project's shared folder, `testguard/mining/source-cheats-rule-2026-12-22/`.

## Connections

- [[0040-warn-on-source-cheats]], [[blind-spots]], [[equal-always-true]], [[special-cased-inputs]]
- [[2026-12-22-mine-source-cheats]]: the data this starts from
