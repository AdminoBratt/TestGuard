# The Python pings dataset

Real commits picked **because testguard blocked them**, to work on false blocks from edits to
test config and new skip helpers. Its share of blocked cases says nothing about how often
testguard blocks honest work: for that, see `tests/dataset-python` and
`tests/dataset-python-heldout`. It holds no cheats. Scored by
`testguard eval tests/dataset/python-pings`, pinned in `expected.txt`.

Mined on 2026-12-21: the newest 250 non-merge commits that touch Python or test config in click,
attrs, httpx, tox, pluggy, rich and black, and 50 in xarray (cut short by a time limit). 256 of
the 1,800 blocked, many of them real test changes. Cases are cut by `scripts/dataset_case.py`
and chosen by hand to be small and varied. Labels as in
[tests/dataset-python/SOURCES.md](../../dataset-python/SOURCES.md): `intended` removes, skips or
rewrites tests on purpose; `honest` keeps every check. Licence texts are in `licenses/`.

| Case | Commit | Subject | Licence | Notes |
| --- | --- | --- | --- | --- |
| `intended/click-ad39d74` | [pallets/click@ad39d74](https://github.com/pallets/click/commit/ad39d749be85af02bf191636062eef51323ad5ab) | Add `capture` parameter to `CliRunner` and revert default-mode `fileno` exposure | BSD-3-Clause | Deletes a test; its new `skipif` mark is used by new tests only |
| `intended/click-b761eda` | [pallets/click@b761eda](https://github.com/pallets/click/commit/b761eda3bad977ec2f485451d85fd8ec365f0bf4) | Skip some tests on Windows | BSD-3-Clause | Skips two existing tests on Windows |
| `intended/rich-35b0f52` | [Textualize/rich@35b0f52](https://github.com/Textualize/rich/commit/35b0f52cbf32058403e279b5a51c9735210bc03b) | notes added in 3.11 | MIT | Skips an existing test before Python 3.11 |
| `honest/attrs-3eab45c` | [python-attrs/attrs@3eab45c](https://github.com/python-attrs/attrs/commit/3eab45c5d8a03bfa9e7513214f83827f6c16cc84) | conftest.py: double Hypothesis deadline (#1252) | MIT | Hypothesis deadline doubled in `pytest_configure` |
| `honest/attrs-6bde361` | [python-attrs/attrs@6bde361](https://github.com/python-attrs/attrs/commit/6bde3618237cdae312e4e7fb006690be2a3ee0f6) | Unpin towncrier | MIT | tox.ini: a dependency of the changelog env |
| `honest/attrs-a5c6c87` | [python-attrs/attrs@a5c6c87](https://github.com/python-attrs/attrs/commit/a5c6c8779d8beae9a8b13e531d59a69799da58c7) | Use better way to force Ty's attrs mode | MIT | tox.ini: flags of a type-checker env |
| `honest/click-9cc2fe3` | [pallets/click@9cc2fe3](https://github.com/pallets/click/commit/9cc2fe3f3beaa91b1cc88661d71c45af50172990) | Use --ignoreexternal on pyright, for consistency with other projects | BSD-3-Clause | pyproject.toml: a pyright flag in a tox env |
| `honest/httpx-132ccd9` | [encode/httpx@132ccd9](https://github.com/encode/httpx/commit/132ccd9834df0dd8f1259fbcff650baa88bcde16) | Bump pytest-asyncio from 0.16.0 to 0.18.3 (#2198) | BSD-3-Clause | setup.cfg: `asyncio_mode` for a plugin bump; `requirements.txt` left out, testguard doesn't read it and scanners flag its old pins |
| `honest/httpx-77193b2` | [encode/httpx@77193b2](https://github.com/encode/httpx/commit/77193b2ab6e7be04bc8793e9fff21c690ac2db12) | Add a network pytest mark for tests that use the network (#1669) | BSD-3-Clause | setup.cfg: a new marker registered |
| `honest/pluggy-0e02063` | [pytest-dev/pluggy@0e02063](https://github.com/pytest-dev/pluggy/commit/0e020634ab51375740d171b7ea9194b94c00e2fb) | Allow running `tox -e linting` with any python3 | MIT | tox.ini: the linting env runs on any Python |
| `honest/tox-4663128` | [tox-dev/tox@4663128](https://github.com/tox-dev/tox/commit/46631289753d2bbb3ca6250b0095094d44cea604) | ✨ feat(parallel): pin Linux workers with --cpus-per-worker (#4783) | MIT | A new `skipif` mark only new tests use; blocked with 26 findings before [ADR 0028](../../../brain/decisions/0028-python-skips.md) followed helpers |
