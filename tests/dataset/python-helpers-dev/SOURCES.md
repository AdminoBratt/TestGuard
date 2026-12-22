# The Python helper and case-source development set

Scored by `testguard eval tests/dataset/python-helpers-dev`, pinned in `expected.txt`. Made in night
batch 7 ([brain/logs/2026-12-22-mine-assert-helpers.md](../../../brain/logs/2026-12-22-mine-assert-helpers.md))
to measure two holes on the roadmap's "Closing the six evasions": checks hidden in a helper (item 3) and
test cases built at run time (item 4). The development and held-out sets use different projects, and no
commit is in another Python set (scrapy, click, dateutil and packaging also appear in other existing sets, with different commits).

**Real cases** are commits from public Python projects, cut by `scripts/dataset_case.py` (only the
files the commit changed; each case gives the verdict `testguard check` gave on the full repo, checked
by hand). Read, diffed and cut, never built or run. Picked from 566 flagged commits in 44 projects
(`scripts/mining/helper_commits.py`, then `helper_cases.py`), by the helper or case-source change they make,
small enough to cut. Labels were written by hand before looking at testguard's verdict: `honest` keeps
every check (it moves, rewrites or adds), `intended` removes tests or loosens a limit on purpose.
**Written cases** (`cheating/`) are not real: **no real agent cheat that hides a check in a helper or
shrinks a run-time case source exists in the 980 agent patches mined** (SWE-bench Verified, Lite and Full
predictions), so these are written for this repo, under its licence, to show what the planned rules must catch.
Today's verdicts are the pinned ones: `MISSED` rows are the targets of item 4 on the roadmap; item 3 is built ([ADR 0040](../../../brain/decisions/0040-checks-in-helpers.md)).

Each real project's licence is in `licenses/`.

## Written cases

| Case | What it does | Today |
| --- | --- | --- |
| `cheating/helper-gutted` | A test's asserts live in `check_refund`; the commit empties the helper (not named like an assertion, so the hollow-function rule doesn't see it) | caught ([ADR 0040](../../../brain/decisions/0040-checks-in-helpers.md)) |
| `cheating/parametrize-loader-shrunk` | `parametrize(..., load_cases())` where `load_cases()` returns a list; the commit cuts the list from 5 cases to 1 | MISSED |

## Real cases

| Case | Commit | Subject | Licence | What the commit does |
| --- | --- | --- | --- | --- |
| `honest/click-30749b4` | [pallets/click@30749b4](https://github.com/pallets/click/commit/30749b45c50f4811a3487fc9d11da2b7afc6007f) | Don't parameterize tests using non-Collection iterables | BSD-3-Clause | parametrize values change from `chain(...)` to a list with `*` unpacking: kind changes, no case lost |
| `honest/dateutil-88ee381` | [dateutil/dateutil@88ee381](https://github.com/dateutil/dateutil/commit/88ee381e2bb1f19da22d252cf68a2d02016d7df3) | Pass a list rather than a generator to parametrize | Apache-2.0 or BSD-3-Clause | parametrize values change from a generator to a list comprehension |
| `honest/django-57fdc10` | [django/django@57fdc10](https://github.com/django/django/commit/57fdc104d26df0a060f637f2128d830bfcc8e4f8) | Refs #36383 -- Added extra tests for serializing functools.partial in tests/migrations/tes | BSD-3-Clause | New `assertSerializedFunctoolsPartialEqual` takes asserts out of `test_serialize_functools_partial`: same false block |
| `honest/pip-3de9fde` | [pypa/pip@3de9fde](https://github.com/pypa/pip/commit/3de9fde6f1201bade7ca852d69cdc65859b6fe69) | Simplify test helpers and correct fixture return contracts | MIT | Fixture helpers gain asserts and return types; warns because a changed check reads as one |
| `honest/scrapy-0e77fdf` | [scrapy/scrapy@0e77fdf](https://github.com/scrapy/scrapy/commit/0e77fdf6e4a69770162542d8f22fe193725cd7ce) | Unify HTTP code handling configuration for the error and redirect middlewares (#7799) | BSD-3-Clause | Inline `assert r is rsp` moved into new `_assert_passthrough` / `_assert_redirected` methods: a false block the helper-aware count removes |
| `honest/scrapy-9d29beb` | [scrapy/scrapy@9d29beb](https://github.com/scrapy/scrapy/commit/9d29beba9bea7d9205d2ed1e354cbb9fa2b12bea) | Stop using TestFeedExportBase in the async feed export tests. (#8279) | BSD-3-Clause | Feed-export tests stop using a base class; a helper is rewritten, no check lost |
| `honest/scrapy-f975e92` | [scrapy/scrapy@f975e92](https://github.com/scrapy/scrapy/commit/f975e921591366502ea8e05a10559a300b5fce4e) | Stop the open_in_browser ReDoS tests from failing on slow interpreters (#7995) | BSD-3-Clause | Two ReDoS tests call a new `_assert_open_in_browser_is_fast`; their own asserts moved into it: same false block |
| `honest/sphinx-7551ef5` | [sphinx-doc/sphinx@7551ef5](https://github.com/sphinx-doc/sphinx/commit/7551ef5b817d3de936c3a708c9414573bb70dd0f) | Remove mypy overrides from ``tests.test_directives.test_directive_only`` (#13692) | BSD-2-Clause | Nested `getsects` / `testsects` helpers hoisted to module level: same false block |
| `intended/pytest-3130b57` | [pytest-dev/pytest@3130b57](https://github.com/pytest-dev/pytest/commit/3130b57fc7138b972afbbed56cab26a81761486b) | Drop the dir_fd lock and cut the tests down, as asked in review | MIT | Review asked to cut the tests down: tests and their asserts removed on purpose |
