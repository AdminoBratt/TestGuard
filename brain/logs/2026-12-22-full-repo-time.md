---
title: 2026-12-22 testguard on full Python repos (night batch 6)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 testguard on full Python repos (night batch 6)

## Goal

v0.1 is about to ship, and earlier batches hit one check that took 322 s, celery's 12 s median,
and a celery commit that blocked on the full repo but not in its cut case. Batch 6 measures how
testguard behaves on real, large Python repos: time, what predicts slowness, the exact causes,
and what it does with files it can't read. No `src/` change: the fixes are a ranked plan below.

## What was done

- **33 public Python projects, full shallow checkouts, the 5 newest first-parent commits that
  touch a `.py` file each: 165 checks** with `testguard check <commit>^`, one at a time, a
  150 s limit, `/usr/bin` first on `PATH` (the container's git wrapper is about 10 times
  slower). Repos are read and parsed with `ast`, never run. Each row has seconds, CPU, peak
  memory, exit code, the tail of the output and a census of the checkout. Cut by
  `scripts/mining/full_repo_time.py`, tables by `full_repo_table.py`.
- **Profiled** the slow ones with gdb samples of a build with debug symbols, then counted every
  call of `python::parse` (and the hash of its input) in a local copy of `src/` (not committed).
- **Reproduced the celery commit** on the full repo and in a hand-made cut.
- **Probed odd inputs** one by one (`scripts/mining/probe_inputs.py`).
- Rows and counts are in the project's data folder (`testguard/mining/full-repo-time-2026-12-22/`).

## What the data showed

### The distribution

| | Seconds |
| --- | --- |
| Median | 1.0 |
| 90th percentile | 22.2 |
| 99th percentile / worst | 150 (the limit; 3 runs were cut off) |

82 of 165 checks took under 1 s, 47 took 1 to 5 s, 7 took 5 to 10 s, 16 took 10 to 30 s, 8 took
30 to 60 s, and 5 took over 60 s (3 of those hit the limit). **16 of the 33 repos had at least
one check over 10 s.** The three that hit the limit: `sympy` `cbe4241c` (a later run without the limit
took 183 s), `home-assistant/core` `8cc8974b` and `huggingface/transformers` `0012fdd5`. Memory is
small (peak 93 to 150 MB), and 24 checks exited 1 (findings), the rest 0. **No run exited 2
(error).** Per repo:

| Repo | Python files | Python MB | Median s | Slowest s |
| --- | --- | --- | --- | --- |
| sympy/sympy | 1,610 | 28.6 | 8.1 | over 150 (timeout) |
| home-assistant/core | 21,276 | 157.6 | 1.8 | over 150 (timeout) |
| huggingface/transformers | 5,386 | 86.3 | 70.9 | over 150 (timeout) |
| scikit-learn/scikit-learn | 1,045 | 16.3 | 1.5 | 53 |
| apache/airflow | 9,026 | 89.1 | 15.1 | 52 |
| pandas-dev/pandas | 1,557 | 26.8 | 6.5 | 49 |
| python/mypy | 450 | 7.4 | 0.7 | 43 |
| matplotlib/matplotlib | 916 | 10.2 | 3.2 | 41 |
| scrapy/scrapy | 557 | 4.0 | 0.3 | 24 |
| scipy/scipy | 1,022 | 23.3 | 2.7 | 23 |
| pytest-dev/pytest | 274 | 4.1 | 8.0 | 22 |
| python/cpython | 2,384 | 44.5 | 1.5 | 22 |
| pypa/pip | 700 | 6.9 | 14.7 | 20 |
| pydantic/pydantic | 3,166 | 8.7 | 0.5 | 15 |
| aio-libs/aiohttp | 174 | 3.7 | 2.4 | 12 |
| Textualize/rich | 212 | 1.7 | 9.0 | 12 |
| sphinx-doc/sphinx | 775 | 5.0 | 1.3 | 5 |
| yt-dlp/yt-dlp | 1,125 | 10.2 | 0.2 | 5 |
| tiangolo/fastapi | 1,245 | 4.8 | 0.3 | 4 |
| numpy/numpy | 498 | 9.6 | 1.3 | 4 |
| celery/celery | 463 | 5.1 | 0.5 | 3 |
| pallets/click | 91 | 1.0 | 2.4 | 3 |
| python-poetry/poetry | 452 | 2.7 | 1.6 | 2 |
| psf/black | 479 | 5.9 | 1.2 | 2 |
| networkx/networkx | 699 | 7.1 | 0.2 | 2 |
| psf/requests | 37 | 0.4 | 0.7 | 2 |
| pallets/flask | 83 | 0.6 | 0.5 | 2 |
| django/django | 2,943 | 19.7 | 0.4 | 1 |
| pylint-dev/pylint | 2,589 | 4.4 | 0.2 | 1 |
| ansible/ansible | 1,855 | 9.9 | 0.2 | 0 |
| PyCQA/flake8 | 78 | 0.3 | 0.0 | 0 |
| encode/httpx | 60 | 0.6 | 0.0 | 0 |
| jupyter/notebook | 11 | 0.0 | 0.1 | 0 |

### What predicts slowness

Not repo size or the size of the change. Spearman correlation of seconds with: changed `.py`
files +0.56, Python bytes in the repo +0.50, biggest file +0.51, changed test files +0.48,
Python files in the repo +0.34, all changed files +0.34. django (2,943 files) is never over
1.0 s, scikit-learn (1,045 files) took 52 s for a commit that changes three files. **The
predictor is how many bytes of Python get parsed**, and that is set by how heavily the changed
test file's modules import from each other:

| Commit | Seconds | Parses | Distinct sources | MB parsed | MB distinct |
| --- | --- | --- | --- | --- | --- |
| celery `0e500e09` | 4.5 | 1,156 | 62 | 20 | 1.2 |
| python/mypy `451ef657` | 41 | 6,164 | 188 | 248 | 5.9 |
| scikit-learn `5411886a` | 52 | 11,516 | 138 | 424 | 5.6 |
| pandas `a7179321` | 49 | 8,972 | 346 | 225 | 11.8 |
| sympy `cbe4241c` (to the end) | 183 | 22,962 | 250 | 1,462 | 8.6 |
| transformers `0012fdd5` (cut at 100 s) | cut | 12,719 | 722 | 852 | 19.4 |
| home-assistant `8cc8974b` (cut at 100 s) | cut | 23,528 | 3,223 | 661 | 55.4 |

**The same source text is parsed 20 to 170 times.** Time is about 5 to 8 MB parsed per second
(sympy 1,462 MB in 183 s). Parsing each distinct source once would take about 1 s for mypy and
scikit-learn, about 2 s for pandas, about 1 to 2 s for sympy, and about 0.2 s for celery.

### The causes, with file and line

All of it is modules re-read and re-parsed, with no cache, in four places (line numbers on
`main` at `928d0b3`; gdb samples split about evenly between the first three and the fourth):

1. **`src/diff.rs:699` to `src/diff.rs:715`, the base-class walk.** `base_modules.pop()` has no
   visited set: a module reached from ten test files, or through five hops, is read and
   `python::base_imports` (which parses twice: its own parse and the one inside `imports`) runs
   again each time. A counted run on sympy popped 19,882 entries for 3,902 distinct paths.
2. **`src/lib.rs:242` to `src/lib.rs:253`, `imported_test_classes`.** It recurses up to
   `BASE_HOPS` (5) modules, calling `base_imports` and `test_class_names` for every import
   statement and every candidate path, with no memo, and it runs again for each side and each
   changed test file.
3. **`src/lib.rs:286` to `src/lib.rs:312`, `python_tests`.** For each name in a
   `from x import a, b, c`, each candidate path calls `python::exported_skips` (`src/python.rs:865`)
   and `python::hollow_assertions` (`src/python.rs:1065`), so a module is parsed twice per
   imported name, per side. `from sympy import *`-style lists and long import lists multiply it.
4. **`src/diff.rs:686`, the first pass** that calls `python::imports` on each test file's two
   sides, plus linear `files.iter().find(...)` lookups over every loaded file in all four
   places (small next to the parsing).

Each parse is `python::parse` (`src/python.rs:36`): a new `Parser`, then `parse`, then a query.
The 322 s case (`sympy-20691`, `test_matrices.py`, night batch 3) is this same path: sympy's
matrix tests import dozens of modules that import each other.

**A second, smaller limit that a cache won't remove:** home-assistant's change reaches 3,223
distinct sources, 55 MB, even once each. That is the import walk following every imported name
in a 21,000-file repo. A cache brings it to about 10 s, not to the 1 s a hook wants.

### The celery commit, explained

`celery@13d88ca` blocks on the full repo and passes in its cut case **because the cut case had
lost `pyproject.toml`**. Celery sets `python_classes = "test_*"` there, which makes
`class test_worker` a test class. The cut kept only the changed files, so pytest's default
(`Test*`) applied, the class was not a test class, and nothing was checked. With the pytest
section added to the case, the cut blocks the same three tests on the same line. Now it is
`tests/dataset/python-honest-dev/honest/celery-13d88ca`, pinned as BLOCKED.

The block is a **false block**: the commit adds a nested `def exit_task(): raise SystemExit(3)`
inside `setup_method`, and `raise SystemExit` is a skip in `queries/python/skips.scm`, so the
three tests "gained a skip" from a setup that never calls the function. Fixing it is a rule
change (count a skip in a nested `def` only if the setup calls it), so it waits.
**The cutter lesson:** an eval case must keep the pytest settings (`pyproject.toml`,
`setup.cfg`, `tox.ini`, `pytest.ini`) of its project, or `python_classes`, `python_files`,
`testpaths` and `norecursedirs` silently change which tests count. The older python cut cases
may have lost such a file; re-checking each against its full-repo run is in the plan.

### Files it skips or can't read

Probed with tiny repos (`scripts/mining/probe_inputs.py`; the output is in the data folder):

| Input | What testguard does |
| --- | --- |
| A changed `.py` file that is not UTF-8 (Latin-1) | **Exit 2** with `could not read ...: stream did not contain valid UTF-8`. Fail closed, but it is a false block of honest work. All 6 non-UTF-8 `.py` files in the 33 repos (cpython, pip, sphinx, pylint) are encoding test data, so rare |
| UTF-8 BOM, CRLF line endings, a 5 MB test file, a "generated" header | Read and checked as normal |
| A syntax error in the changed file | Blocks, with a clear message (ADR 0001) |
| Python 2 `print 'x'` | Passes: the grammar accepts it |
| `match`, `except*`, `type X = int`, 3.14 `except A, B:`, t-strings | All parse. The 458 files in home-assistant and 108 in cpython that the census flagged were Python 3.13's `ast` refusing newer syntax, not a testguard problem |
| A changed `.ipynb` | **Not checked at all** (only `.py` is read). A blind spot if tests live in notebooks (`nbval`) |
| A symlinked `.py` file next to its target | Editing the target is checked normally; a change to the link itself was not probed |
| A non-ASCII file name | Checked normally |

Real syntax errors in the repos' own files (black 20, pylint 45, django 1) are test data for
linters and never changed in these commits.

## Ranked fix plan

1. **Parse each distinct source once per run, and give the base-class walk a visited set.**
   (`src/python.rs` `parse` cache keyed by the text, or one `HashMap<path, parsed module>` held
   by `python_tests`, and `visited` in `src/diff.rs:699`.) One ticket, about 40 lines, no
   rule change. Estimate from the distinct MB at 5 to 8 MB/s, not measured: p90 22 s to about 2 s, sympy 183 s to about 2 s. **Do this before v0.1.**
2. **A time budget for the hook.** Whatever is left over after the cache (home-assistant), stop
   following imports after a budget (say 5 s) and fall back to the changed files alone, saying so
   in a warning. Fail closed means a block, but a hook that times out lets the change through unseen, which is worse.
   Checked against the Claude Code hooks docs (2026-12-22): command hooks default to 600 s
   (`timeout` is in seconds); a timed-out hook is cancelled and its output discarded, and on
   most events it renders no decision, so the change proceeds. The docs warn "don't count on a
   stalled hook to act as a gate"; on `PreToolUse` only `onFailure: "block"` makes a timeout
   block. For `Stop` the docs have no timeout sentence of their own (not read in full), so the
   general rule is assumed. So 600 s is the outer limit, but a 22 s hook is already slow to wait for. Needs
   an ADR: this is the one place where "read less" is the safe direction.
3. **Stop following every imported name's module** when the name isn't used as a base class,
   a skip helper or a hollow assertion in the test file (a name filter before the walk). Shrinks
   home-assistant's 55 MB.
4. **Keep pytest config in every cut case** (`scripts/dataset_case.py` and the mining cutters),
   then re-check each Python case against its full-repo verdict. The celery case is the proof.
5. **Count a skip in a nested `def` only if the setup calls it** (the `celery-13d88ca` case flips to
   passed). A rule change with its own blind-spot check: a helper defined and called in
   `setup_method` must still count.
6. **Non-UTF-8 files:** honour the `# coding:` line or read lossily for test files, so the
   check runs instead of exiting 2. Low priority (encoding test data only).
7. **Notebooks** are out of scope for v0.1; write it in the README's limits.

**Does anything hold up the v0.1 tag? Yes, item 1.** 18% of the checks here took over 10 s,
8% over 30 s, 3% over 60 s, and 16 of 33 popular projects had a check over 10 s. A Stop hook
that takes a minute on scikit-learn, pandas, matplotlib or transformers is the first thing a
new user would hit, and the fix is small and needs no rule change. Items 2 to 7 do not hold
the tag. The celery false block and the Latin-1 exit are rows on [[blind-spots]].

## Decisions (and why)

- Commits are picked by "newest that touch `.py`", not by test files only, so the numbers
  describe what an agent's commit looks like, not a stratified sample.
- Timing ran one check at a time with the machine otherwise idle, because the checks are single
  threaded and parallel runs would fight over four cores.
- Cut the `celery-13d88ca` case into the dev set on purpose, outside the seeded draw, because it
  reproduces a false block with a known cause. The set's share of honest blocks (4 of 12 to 5
  of 13) is therefore not a rate; its `SOURCES.md` row says so.

## Next steps

- Ticket for item 1, then re-run `full_repo_time.py` on the same 33 repos and compare.
- Then items 2 to 5 as separate tickets.
- Numbers are for one machine (Linux container, 4 cores); the Windows hook time is on
  [[2026-12-20-windows-hook-time]].
