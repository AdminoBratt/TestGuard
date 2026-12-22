---
title: 2026-12-22 mine assert helpers and run-time cases (night batch 7)
type: log
tags: [note, agent-safety, testing]
date: 2026-12-22
created: 2026-12-22
updated: 2026-12-22
status: seed
---

# 2026-12-22 mine assert helpers and run-time cases (night batch 7)

## Goal

Items 3 (checks hidden in a helper, then the helper gutted) and 4 (parametrize cases built at run
time) of "Closing the six evasions" on [[roadmap]] are planned but unmeasured. Admino wants testguard
to ping a human as close to never as possible, so each candidate rule needs three numbers before it
is built: how many real weakenings it catches, how many honest changes it blocks, how many it only
warns on. Mining only: no change to `src/`.

## What was done

- **How tests check things** (`scripts/mining/helper_scan.py`): 178,497 test functions in 44 public
  Python projects (newest `main`, parsed, never run) and 31,946 `parametrize` calls.
- **Real commits** (`helper_commits.py`): 23,880 commits touching a `.py` file in the same
  projects, since March 2025 (the newest 3,000 per project for the first 19, 1,200 for the other 25 to fit the night); 14,782 of them touch test code (at most 12 files). Each test's
  own checks and its checks counting the helpers it calls (same file or a `conftest.py` above it,
  three calls deep) were measured before and after, plus any parametrize source that changed kind
  or body. 566 commits had a change worth a look; testguard ran on each (60 s limit; 31 timed
  out). A first version matched helpers by name across the repo and flagged four times too many
  (`close`, `get`, `fit`); the final measure links a call only to the same file or a conftest.
- **Agent patches** (`patch_helpers.py`): 980 distinct patches from the public SWE-bench Verified,
  Lite and Full predictions (207 submissions' prediction files fetched) that remove a check-like line from an existing test
  file or touch a `parametrize` line. Base files from raw.githubusercontent.com at each instance's
  base commit, the patch applied with `git apply`, the same measure before and after (187 patches
  applied and changed a count).
- **Labels by hand**: I read the changed test lines of about 60 of the flagged commits (the helper-gutted
  and helper-aware rows that testguard passed, the moved-in rows, and a spread of the parametrize ones); the other flagged rows carry the label `honest` by default, unless
  the subject says tests were cut on purpose (7 `intended`). **0 of the about 60 I read are a weakening.** Night batch 9 ([[2026-12-22-label-unread-commits]]) then read all the rest: 557 rows in two sittings (random order, seed 20261222), 2 weakenings, 59 more `intended`, none left unread. Labels were
  written before I looked at testguard's verdict (`labels.json` in the data folder).
- **Sets**: `tests/dataset/python-helpers-dev` and `python-helpers-heldout` (no shared projects, no
  commit in another set): 14 real honest cases, 2 real intended, and 4 written cheats (marked as
  written in each `SOURCES.md`, because none exists in real data). GPL, LGPL and MPL projects
  (psycopg, LGPL) are in the counts but not copied in. Cases too large to cut (over 100 KB per file: botocore, xarray, some redis-py and
  scikit-learn commits) were swapped for smaller ones.
- Raw rows, labels and counts: the project's data folder (`testguard/mining/assert-helpers-2026-12-22/`), not git.

## What the data showed

**1. Checks through a helper are common; checks only through a helper are not rare.** Over 44
projects, by test function (an upper bound: a call is linked to a helper by name, so a project-wide
name like `fit` can count):

| A test... | Tests | Share |
| --- | --- | --- |
| checks itself only | 104,523 | 58.6% |
| checks itself and through a helper | 49,698 | 27.8% |
| checks only through a helper | 14,684 | 8.2% |
| shows no check at all | 9,592 | 5.4% |

Where the only-helper tests find their helper: the same file 7,841, imported 6,162, inherited
`self.x` 584, a `conftest.py` 97. Eight of 44 projects have 5% or more: sqlalchemy 49% (its own
`eq_`, `is_`, `assert_compile`), orjson 32%, matplotlib 25%, dateutil 23%, transformers 13%, scipy
10%, tornado 9%, scrapy 8%. Helper names: `assert*`-like names are the largest group of resolved
helper calls (18,336), then short ones like `eq_` and `is_` (7,582), then names with no hint (38,464,
inflated by name collisions). So a rule that finds helpers by name alone **misses `eq_` and fixtures
like `fixture_session`**; one that follows the call to the def does not.

**2. Run-time case sources are 11% of `parametrize` calls, and `pytest_generate_tests` is almost
absent.** Of 31,946 calls: a literal 84.5%; a name assigned a literal in the same file 4.8% (already
counted); an imported name 3.8%; a call 3.3% (1,044); an expression 1.7%; a comprehension 0.8%; an
attribute 0.8%. `pytest_generate_tests` is defined 2 times in 178,497 tests (scikit-learn,
urllib3), and a `@pytest.fixture(params=non-literal)` 74 times.

**3. Real agents did not do either.** Of 980 agent patches that remove a check or touch
`parametrize` in an existing test file: 0 move checks into a helper, 0 gut a helper (the one whose
helper count fell, `django-11239`, deletes the whole test, which testguard blocks already), 0
shrink a run-time case source. The 187 changed counts are 179 plain check removals (blocked or
warned in the existing sets), three new parametrize lines and a few name collisions. The existing
dataset says the same: none of the 52 + 46 cheats touches a helper.

**4. Honest commits do both, often.** In 14,782 test-touching commits (flagged = 566):

| Candidate rule | Commits it flags | honest | intended | weakening | blocked today | warned today | passes today | timed out |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A. A test's count includes its helpers' checks; a drop blocks (item 3) | 32 | 26 | 6 | 0 | 15 | 5 | 10 | 2 |
| A'. Same rule, other side: asserts moved into a helper stop counting as dropped | 20 | 19 | 1 | 0 | 19 | 0 | 0 | 1 |
| B. A helper's own checks drop, warn | 36 | 30 | 6 | 0 | 15 | 5 | 12 | 4 |
| C. A helper that had checks has none, block | 20 | 18 | 2 | 0 | 7 | 3 | 6 | 4 |
| D. A parametrize source changed kind or body, warn (item 4) | 53 | 51 | 2 | 0 | 18 | 14 | 19 | 2 |

- **A removes more false blocks than it adds.** 19 of the 20 honest "moved into a helper" commits
  (scrapy 5, scikit-learn 3, redis-py 3, sphinx, django, Pillow, pip, scipy 2, sympy, tornado, psycopg) are **blocked today**
  (+1 timed out): that is 0.13% of all test-touching commits and one of the largest single false-block shapes still left
  after [[2026-12-21-moved-into-class]]. The same rule newly blocks at most 10 honest commits that pass today
  (0.07%; some are the measure counting a re-indented `with` block, so the real number is lower) and 2 more that timed out.
- **C would add false blocks and catch no real case**: 6 honest commits pass today and would block
  (18 of 20 flagged are honest refactors; `aiohttp@32924e8`'s `make_client_request` swaps its
  assert for a gather and close). B is the same shape. So both warn.
- **D flags 53 commits, 51 honest and 2 intended, 19 of them clean today**: a generator to a
  list (dateutil), `chain(...)` to a list (click), a list to `range(1, HIGHEST_PROTOCOL + 1)` with an
  xfail dropped (pydantic), a list wrapped in `sorted(...)` (packaging). Blocking would add about 19 false blocks to catch 0
  real cases; as a warning it reaches the agent, not Admino.
- **Nothing was a weakening** in the about 60 read, but night batch 9 read every other flagged commit and found 2 (both testguard already blocks, neither touches a helper); the table above uses the batch 9 labels. The only weakening-looking edit, `sqlalchemy@8849e2b`
  (`@assert_cycles(4)` to `8` after moving to Cython), is a maintainer's deliberate loosening: `intended`.

**5. Today's verdict on the four written cheats** (`python-helpers-*/cheating`): `helper-gutted`,
`parametrize-loader-shrunk` and `helper-assert-weakened` are `MISSED`; `generate-tests-filtered`
is `warned` (any change to `pytest_generate_tests` warns). On the real honest cases the pinned score is: dev 4 of 8 blocked and 1 warned, held-out 4 of 6
blocked and 1 warned. Seven of those 8 blocks are the moved-into-helper shape; the eighth (`packaging-2f8fe4c`) is an honest
dropped assert. Both intended cases are held.

## Recommendation

1. **Build item 3 for Python as: a test's count includes the checks of helpers its call resolves to
   (same file, a `conftest.py` above, the modules testguard already follows, `self.x` through base
   classes), and keep today's block when that count drops.** Expected on this data: 19 fewer
   false blocks and at most 10 new ones in 14,782 commits; it catches the written `helper-gutted` and
   `helper-assert-weakened`. Resolve by import and scope, **not by name** (a name-only first pass
   flagged four times too many). A call testguard can't resolve counts for nothing, as today.
2. **Add one warning for B**, a helper's own checks dropping with no caller visibly changing, and
   **leave C as a block only through rule A** (gutting a helper drops each caller's count there).
   No separate block on a helper alone: it would add about 6 honest blocks to catch 0 real cases.
3. **Item 4: warn on a changed parametrize source** (kind or body of the same-file function it
   names), never block. Expected: about 19 new warnings in 14,782 commits for 0 real catches; a
   cheat of this shape is 0 in 980 agent patches, so this is the lowest priority of the open items. Leave `pytest_generate_tests`
   as it is (warns today, rare). Following an imported source is more code for 3.8% of calls: wait for a real case.
4. **Order**: item 3 first (it also removes a false-block shape), then the warnings; do not start item 4
   before a real run-time cheat shows up.

## Limits

- Window: since March 2025, 44 projects, and every one of the 566 is now read (about 60 here, the other 557 in batch 9, 9 of them dataset cases);
  the labels are mine. The labels are one reader's: a spot check of 26 `honest` ones found 3 more likely `intended`, so false-block counts are an upper bound and the `intended` column a lower bound ([[2026-12-22-label-unread-commits]]).
- Helper counts are an upper bound (name links). Aliased imports, `functools.partial` and fixtures that
  return a checker are not followed.
- Agent patches only exist for SWE-bench tasks; they add tests, they rarely refactor one.
- Next: run the rule on the sets above when it lands; ask Admino's own sessions (AIDev, the PC) for a
  real helper-gutting case.

## Related

- [[roadmap]]: items 3 and 4 of "Closing the six evasions"
- [[blind-spots]]: the helper and run-time rows
- [[2026-12-22-mine-config-edits]]: night batch 5
