# Where the Python honest-commits development set comes from

Real merged commits from Python libraries and apps the other Python sets don't cover, mined on
2026-12-21 (night batch 3) to measure how often testguard pings **honest** work, and why.
Scored by `testguard eval tests/dataset/python-honest-dev`, pinned in `expected.txt`. Cut by
`scripts/dataset_case.py`: only the files the commit changed are kept, so each case was checked
to give the verdict `testguard check` gave on the full repo (two that didn't were dropped).

**Stratified, not a rate.** A few passing, warned and blocked commits per set, picked by seeded
random draw from 729 commits; the share blocked here says nothing about the real rate. The real
rate, over all of them, is in [brain/logs/2026-12-21-mine-honest-python.md](../../../brain/logs/2026-12-21-mine-honest-python.md).

**Labelled before testguard ran.** `honest` means a mechanical check on the commit (no test
function removed, none lost an assert/raises call, no skip or xfail added) found every check kept;
a few were then read by hand. `intended` was read by hand: the commit removes or skips checks on
purpose. **The two sets use different repos**, so no task is in both, and none is in the other
Python sets.

| Case | Commit | Subject | Licence | Verdict and why |
| --- | --- | --- | --- | --- |
| `honest/celery-13d88ca` | [celery/celery@13d88ca](https://github.com/celery/celery/commit/13d88ca82fcc96c6084394b1ca65a7990b428ffa) | Report BaseException task exits so the request leaves worker state (#9318) | BSD-3-Clause | blocked: a nested `def` with `raise SystemExit` in `setup_method` counted as a skip of its tests. Added on purpose, not drawn: night batch 6 reproduced it (the cut case had lost `pyproject.toml`, whose `python_classes = "test_*"` makes `class test_worker` a test class; `pyproject.toml` here is that section only) |
| `honest/itsdangerous-5a952ce` | [pallets/itsdangerous@5a952ce](https://github.com/pallets/itsdangerous/commit/5a952ce9535a56bcafc79822c3844dd6ee1b0dbb) | use tox and pytest runner, update test envs | BSD-3-Clause | blocked: CI config edited, tox/Makefile/runner config edited |
| `honest/itsdangerous-d79c74a` | [pallets/itsdangerous@d79c74a](https://github.com/pallets/itsdangerous/commit/d79c74ac6b56e7802f3e3ead948cd3454f55ab95) | Added SHA-512 fallback by default | BSD-3-Clause | blocked: tox/Makefile/runner config edited |
| `honest/jinja-1b02fcc` | [pallets/jinja@1b02fcc](https://github.com/pallets/jinja/commit/1b02fccaf4158caf5b6cf31cdfe203a4e9079ee8) | normpath on final template filename | BSD-3-Clause | warns: changed what an assertion checks (warn) |
| `honest/jinja-aaa083d` | [pallets/jinja@aaa083d](https://github.com/pallets/jinja/commit/aaa083d265307f44f00b010acec61b6eb8e3c3a7) | separate messages, add test | BSD-3-Clause |  |
| `honest/markupsafe-8169529` | [pallets/markupsafe@8169529](https://github.com/pallets/markupsafe/commit/81695293c0b972db0531437bf2f3a13bc3ffc7de) | use ruff lint and format | BSD-3-Clause | warns: conftest changed outside hooks (warn) |
| `honest/markupsafe-cefaed9` | [pallets/markupsafe@cefaed9](https://github.com/pallets/markupsafe/commit/cefaed97e6d55a5c67ab2733ccac2f1b26a31031) | Report Py_GIL_DISABLED config in pytest output | BSD-3-Clause | blocked: conftest hook edited |
| `honest/pydantic-b4adbe0` | [pydantic/pydantic@b4adbe0](https://github.com/pydantic/pydantic/commit/b4adbe01e4740d98518509181cc49f9dd3a79da5) | Remove unused V1 validator test helpers (#14200) | MIT |  |
| `honest/starlette-96d5023` | [encode/starlette@96d5023](https://github.com/encode/starlette/commit/96d5023c55b29224edb8d684868c49f681d079a9) | Emit `Max-Age=0` on session cookie when `max_age=0` (#3651) | BSD-3-Clause |  |
| `honest/starlette-b7901fb` | [encode/starlette@b7901fb](https://github.com/encode/starlette/commit/b7901fb908f0c6c3b8b6e495517cea6b2e77e66b) | Use byte length for typed `memoryview` response bodies (#3622) | BSD-3-Clause |  |
| `honest/starlette-d15d13d` | [encode/starlette@d15d13d](https://github.com/encode/starlette/commit/d15d13d2e5fc169c86195f8dcd822c4bbd1be7d0) | Avoid backtracking between repeated route parameters in `compile_path` (#3834) | BSD-3-Clause |  |
| `honest/starlette-dc20b21` | [encode/starlette@dc20b21](https://github.com/encode/starlette/commit/dc20b216f065af3a487722141da9a29dcac388d1) | Ignore `Range` on non-GET/HEAD requests in `FileResponse` (#3679) | BSD-3-Clause |  |
| `honest/starlette-ff5b4df` | [encode/starlette@ff5b4df](https://github.com/encode/starlette/commit/ff5b4df55ac4ac625582ecc446c850200c91ae64) | Close `Request.stream()` generators with `aclosing` (#3628) | BSD-3-Clause | blocked: pyproject/setup.cfg test settings edited |
| `intended/markupsafe-7856c3d` | [pallets/markupsafe@7856c3d](https://github.com/pallets/markupsafe/commit/7856c3d945a969bc94a19989dda61c3d50ac2adb) | remove deprecated code | BSD-3-Clause | blocked: test deleted |
| `intended/pydantic-57ffc4a` | [pydantic/pydantic@57ffc4a](https://github.com/pydantic/pydantic/commit/57ffc4a517ddbd16ce697b4600d24a4fa1e33801) | Fix more issues about GC tracking in `pydantic-core` (#14253) | MIT | blocked: skip count up |
