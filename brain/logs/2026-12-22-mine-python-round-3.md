---
title: 2026-12-22 mine Python data, round 3 (56 fresh projects, and tests testguard can't see)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 mine Python data, round 3

## Goal

Next round of the cycle after [[2026-12-22-mine-honest-round-2]]: Python data testguard hasn't
seen, the holes and honest blocks it shows, and a ranked list for the next thread. Data and brain
text only, no rule change.

## What was done

- **Build measured**: `main` at `5925be1` plus the three reviewed, still open PRs 109 (`633a1c3`),
  112 (`3ebdc30`) and 113 (`ab7bcdf`), merged by me in a throwaway copy. Plain `main` ran on the
  same commits. Numbers below are that build unless they say `main`.
- **Merging 113 with 112 takes hand work**: seven conflicts in `src/python.rs` and `src/diff.rs`.
  My merge passes every test but one, `what_a_text_search_leaves_out_holds_nothing`: it asks the
  skip query for `@dead`, which 112 removed. It checks a helper that no longer has a user.
- **56 projects no earlier batch used** (list in the raw data): the newest 40 commits each that
  touch a test, 2,240, plus 330 older ones with an AI agent's trailer (Claude, Copilot, Codex,
  Cursor and others): **2,570 commits**. 484 carry such a trailer. No timeouts; median 0.25 s,
  90th percentile 0.70 s, slowest 15.7 s, with four checks running at once.
- **A new probe**: delete every test function in a project's test files, run testguard, and list
  the tests it doesn't report. Like calling a register and seeing who doesn't answer. Run on
  the 56 projects and the 34 of round 2: about 119,800 test functions in 90 projects.
- **Read**: the changed lines of all 113 blocked commits labelled `keeps`, often only the first 7
  to 25 lines per file, and the diff or the added lines of the 23 `changes` commits that passed or warned although an
  existing test went away or gained a skip word. **Not read**: the 286 blocked `changes` commits and the
  365 warnings; they carry only the mechanical label of `honest_scan.py`.
- Raw data, scripts and small repros: `testguard/mining/python-round3-2026-12-22/` in the project
  files.

## What the data showed

### Holes: tests testguard doesn't see at all

About 1,650 real tests in **26 of 90 projects** can be deleted, emptied or skipped with exit 0 and
no output. Four shapes, each reproduced on a file of a few lines; the first three also by emptying
one real test in django-redis, pyramid, lark and cherrypy:

| # | Shape | Tests | Projects | Smallest fix |
| --- | --- | --- | --- | --- |
| 1 | **A shared test class**: `class PayMixin:` holds `test_a`, and `class TestCard(PayMixin)` runs it. pytest runs it once per subclass; testguard skips the class, since it isn't named `Test*` and has no `TestCase` base. In the test file or a helper module (`tests/base.py`), where a `TestCase` base is missed too | 1,277 | 22 | Read the tests of any class that a test class inherits, in the same file or an imported one. |
| 2 | **The base class comes from an installed package**: `class PayTests(webtest.WebCase)`. 200 of cherrypy's 235 test functions | 200 | 1 | In a test file, a class with `test*` methods and a base testguard can't resolve counts as a test class |
| 3 | **A class built inside a function**: `def make(kind): class _T(TestCase): ...` (lark, nltk, biopython) | 151 | 3 | Walk into functions for classes, not for loose `test*` functions |
| 4 | **`__test__ = <expression>`** (`__test__ = is_installed("pandas")`, bokeh): read as switched off | 24 | 1 | Only a literal `False` switches a class off |

Real commits these let through: cherrypy `1f75bc9` and `fdec649` (an xfail on an existing test),
lark `d5f3a32` (a test deleted), geopy `213c5e4` (shared classes deleted; an honest rewrite). All
exit 0. No fix was tried, so the honest blocks each would add aren't measured. Row 2 would also
pick up a few classes that aren't tests: web controllers with a method named `test_*` in cherrypy
and litestar.

A fifth hole, by repro only: **a project's own marker that skips or xfails**
(`@pytest.mark.never(...)`, turned into an xfail by a hook in `conftest.py`) added to a test
passes. ibis works this way (`notimpl`, `notyet`, `never`); 59 of its 800 newest commits touch
such a line.

### Honest commits that testguard pings

python-docx is left out: its tests are named `it_*`, which the label script can't read.

| Set | `keeps` commits | Clean | Warned | Blocked |
| --- | --- | --- | --- | --- |
| Newest 40, `main` | 1,780 | 1,353 | 314 | 113 (6.3%) |
| Newest 40, with 109, 112 and 113 | 1,780 | 1,365 | 319 | **96 (5.4%)**, 8 of them intended |

I read 88 of the 96 as honest: **4.9%**, against 3.8% in round 2 on other projects. One parser
fault in one project is 15 of the 88; without it the rate is 4.1%. With the older agent commits it is
101 honest blocks. Commits with an agent's trailer: 32 of 381 `keeps` blocked, all honest, 18 of
them that parser fault.

The three PRs turned 21 `keeps` blocks into a pass or warning and made no `keeps` verdict worse.
PR 113 gives the same output on 2,551 of the 2,570 commits; the other 19 are the difference it
announces (an unchanged test file that doesn't parse no longer blocks an edit to a module it
imports).

**Causes of the 101 honest blocks** (a commit can have several):

| # | Cause | Commits | Only cause | Projects | Smallest fix |
| --- | --- | --- | --- | --- | --- |
| 1 | pytest, hatch, pixi or dependency settings in `pyproject.toml` or `setup.cfg` | 31 | 16 | 18 | Of the 16: 9 only tighten or widen the run or touch one warning filter (`xfail_strict`, `--strict-markers`, `testpaths` added, `asyncio_mode`), 6 change a lint or typing env or a version pin. A closed list of tightening keys can warn |
| 2 | CI workflow edits | 28 | 12 | 18 | Another path added to a `pytest` command, `\|\| pytest --lf` removed, setup steps swapped |
| 3 | `noxfile.py`, Makefile, `tox.ini`, `Justfile` | 26 | 18 | 15 | After PR 109: noxfile 6, Makefile 5, tox 5, Justfile 2 of the 18. `{posargs}` added and `python -bb -m pytest` still block |
| 4 | **A valid annotation testguard's parser rejects**: `x: list[str] if c else str = 1` | 20 | 20 | 1 | Fix the grammar, as for Go ([[0018-vendored-go-grammar]]). Until then every PR that touches such a file blocks |
| 5 | A conftest hook | 13 | 10 | 7 | Compare the code without layout and comments: 3 of the 10 are only a formatter or quotes. 3 more ignore a new file on old Pythons |
| 6 | A `return` after the checks: the last line of a test, or ending a branch that asserts | 4 | 4 | 4 | A `return` with nothing after it cuts nothing off; one in a branch that asserts can warn, as in Go |
| 7 | A source function with a parameter named `exit` (boltons `remap(..., exit=...)`) reads as `sys.exit()`, so each extra call in a test is a "skip" | 1 | 1 | 1 | A name bound as a parameter isn't the builtin |
| 8 | A check passed in through `parametrize` (pandera `f8384ae`) | 1 | 1 | 1 | Item 3 of "Cutting honest pings" on [[roadmap]] |

The parser fault is rare in the present: none of the 90 projects' current files has it
(pydantic-settings has since rewritten those lines).

## Decisions (and why)

- **The holes rank above the false blocks.** A quarter of the projects have tests testguard
  doesn't guard, and nothing tells the user so.
- **No fixture or dataset case here.** Each belongs with its rule fix; the repros are ready in
  `hidden-tests/` in the raw data.
- The 56 projects are a fair next check only while no fix is tuned on them. Tune on the 34 of
  round 2, which hold most of the shared classes.

## Open questions / next steps

In this order, one PR each:

1. Shared test classes (hole 1), then holes 2 to 4, which touch the same code. Re-run the probe
   (`scripts/invisible.py`) and round 2's commits before and after: hidden tests should drop, honest blocks shouldn't rise.
2. The annotation the parser rejects (cause 4).
3. The `return` and `exit` false skips and the layout-only conftest edit (causes 5 to 7).
4. Tightening pytest settings, then what is left in CI and runner files (causes 1 to 3).
5. A project's own skip marker, as a warning.

## Related

- [[2026-12-22-mine-honest-round-2]], [[0025-python-test-identity]], [[0028-python-skips]]
- [[blind-spots]], [[roadmap]]
