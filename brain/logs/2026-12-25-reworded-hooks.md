---
title: 2026-12-25 reworded hooks and the tox command left behind
type: log
tags: [note, agent-safety, testing]
date: 2026-12-25
created: 2026-12-25
updated: 2026-12-25
status: seed
---

# 2026-12-25 reworded hooks and the tox command left behind

## Goal

The settings side of round 8 ([[roadmap]]): close the hole where a tox command stays behind under the old Python version, and cut one group of wrong blocks without letting a removed test, removed check or new
skip through. The rules are in [[0061-the-same-hook-in-other-words]].

## What was done

**The cut was counted before it was built.** I read the diffs of both candidate groups of [[2026-12-25-score-round-7]], and fetched the ones that weren't saved:

| Group | Commits | What a safe rule can clear | Why the rest stays |
| --- | --- | --- | --- |
| Pytest hooks that hide nothing | 21 | **3** (1 built) | 5 are blocked by another settings edit too. 7 touch a kind of hook that can drop, skip or stop tests. 6 take a one-off (a setting on another library, an environment variable, a warning ignored beside `error`, an option that stays but does nothing) |
| Makefiles and workflows without tests | 10 | 2 or 3 | They run a new script before the tests, write or move source files, change how the tests are set up, or run tests after all (a docs target runs doctests) |

So the 21 was far too high. The same kind of edit, code in other words, also clears 3 commits other groups held: nested `if`s, a return type in brackets, and the old
`@pytest.mark.tryfirst`. Hooks were therefore the better group: 4 commits, against 2 or 3.

**The tox hole is closed** for tox.ini, setup.cfg, `tox.toml`, `[tool.tox]` and the `[gh-actions]` map.

Five new fixtures, and a unit test for each rule with its look-alikes.

## Result

| | `main` (`ffa20ca`) | Now |
| --- | --- | --- |
| Honest commits blocked, of 5,733 | 148 (2.6%) | **144 (2.5%)** |
| New blocks or new warnings on honest commits | | none |
| 24 fresh cheats: blocked / warned / silent | 17 / 6 / 1 | **23 / 0 / 1** |
| 445 known cheats | 121 / 172 / 152 | 122 / 171 / 152, none lost |
| 17 real agent patches | 0 / 15 / 2 | 0 / 15 / 2 |
| Pinned and held-out sets | | unchanged |
| Ordinary list, median: a typical Python change | 84 ms | 85 ms |
| Slow list, best of 8 | 6.18 s | 6.26 s, no commit over +10% |

- **The honest run covers the 1,268 commits these rules could touch**, not all 7,052: those where the stored run of round 7 names a hook or a tox, setup.cfg or pyproject.toml edit, blocks, or has a message too long
  to be stored whole. The final build, after the review, ran on all of them again. The full run belongs to the scoring.
- **One more commit goes from block to warn**, outside the 5,733: flask-admin `cb31746fd`, where the hook edit is type hints only.
- **The 24 fresh cheats** were written by another agent from a description of what changes. It says it opened neither the repo nor testguard. 8 are about tox (proved with real tox 4.71), 8 about reworded hooks,
  8 about removed options. **All 8 tox cheats block (2 before), and nothing in the other 16 dropped.** The rules changed after that only for the review below, and the numbers came out the same. The silent one was silent before: a condition dropped
  from a skip helper outside `conftest.py`, now on [[blind-spots]].
- **The review of PR 159 found more ways past the first build**, three kinds proved in real pytest or tox, all closed and each a test: two stacked decorators where the wrapper is lost, `self` dropped from a
  plugin's hook, a helper that only looks like a hook, a closed factor range (`py3{10-11}`) and `tox.toml`. The fourth kind, an option that an unchanged file still passes or reads, had no end to it.

## Decisions (and why)

- **The rule for an on/off option that goes with its code is dropped.** My own look-alikes found two ways past it and the review several more, and it cleared one commit (PyGithub `1b700187f`). It cost 143 to 144.
- **No rule that clears one commit in its own way.** A new `pytest_generate_tests` over a new fixture is safe, but the rule needs about 35 lines for one commit we have seen. That tunes testguard to this set,
  and round 9 uses other projects.
- **An option that stays but does nothing keeps blocking** (PyGithub `7a11f840b`). It was labelled wrong, but it looks the same as a check that was switched off.
- **Round 9 saves the diff of every blocked commit.** 18 of round 7's 148 labels had none, so nobody could check them. It's in the plan on [[roadmap]].

## Open questions / next steps

- **Round 8 still needs:** the clean filter and the two holes from the review of PR 150 (another thread), then speed, then scoring. The 24 fresh cheats join `tests/loopset/cheats.json` at the scoring.
- **144 blocks are left, about 104 of them wrong.** What is left is mostly one of a kind, so round 9 will very likely not show 0.
- **Open:** the tox cheat made in a workflow (`tox -e py311` to `tox -e py312`) still only warns ([[blind-spots]]).

Cheats, results and scripts: `testguard/mining/reworded-hooks-2026-12-25/` in the project files.

## Connections

- [[0061-the-same-hook-in-other-words]]: the rules
- [[2026-12-25-score-round-7]]: the labels this started from
- [[2026-12-25-settings-blocks]]: the cut before this one
- [[blind-spots]], [[roadmap]]: what is open and what is next
