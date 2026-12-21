# Where the Python honest-commits held-out set comes from

Real merged commits from Python libraries and apps the other Python sets don't cover, mined on
2026-12-21 (night batch 3) to measure how often testguard pings **honest** work, and why.
Scored by `testguard eval tests/dataset/python-honest-heldout`, pinned in `expected.txt`. Cut by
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
| `honest/aiohttp-359dc41` | [aio-libs/aiohttp@359dc41](https://github.com/aio-libs/aiohttp/commit/359dc410fb03a0bb5ab98b8d6b1a6301a43d2799) | Fix coverage with sysmon (#14526) | Apache-2.0 | blocked: CI config edited, tox/Makefile/runner config edited |
| `honest/aiohttp-719cbef` | [aio-libs/aiohttp@719cbef](https://github.com/aio-libs/aiohttp/commit/719cbefb370bcee89449d55680969edf23a10931) | Reject a multipart preamble longer than max_field_size (#14635) | Apache-2.0 |  |
| `honest/aiohttp-9817ce7` | [aio-libs/aiohttp@9817ce7](https://github.com/aio-libs/aiohttp/commit/9817ce7bff72e60da36e67a2f6f7f88ca16b1790) | Encode the brackets in the digest auth uri test (#14568) | Apache-2.0 |  |
| `honest/jsonschema-64bc217` | [python-jsonschema/jsonschema@64bc217](https://github.com/python-jsonschema/jsonschema/commit/64bc2171624ef201bdbf35e47780348ce30935c5) | Add a typing test for the Validator protocol | MIT | blocked: tox/Makefile/runner config edited |
| `honest/loguru-58e8b73` | [Delgan/loguru@58e8b73](https://github.com/Delgan/loguru/commit/58e8b7318efee74eb226b516ac626fcca54cacfe) | Fix size parsing of "1EB" treating "E" as exponent marker | MIT |  |
| `honest/marshmallow-7dff08f` | [marshmallow-code/marshmallow@7dff08f](https://github.com/marshmallow-code/marshmallow/commit/7dff08fcb7fb40d2772728bb8d8a76b5beff3200) | Raise ValidationError (not ValueError) for NaN in TimeDelta (#3004) | MIT |  |
| `honest/more-itertools-a3d5d2e` | [more-itertools/more-itertools@a3d5d2e](https://github.com/more-itertools/more-itertools/commit/a3d5d2ebf3a0b2ff7f3e0c895e3c775bcc810572) | Clarify how the target result was obtained | MIT | warns: changed what an assertion checks (warn) |
| `honest/packaging-71de7cb` | [pypa/packaging@71de7cb](https://github.com/pypa/packaging/commit/71de7cb379c8b08efb46f099a3b0447ef914a348) | fix(pylock): Don't accept different major prereleases (#1522) | Apache-2.0 OR BSD-2-Clause |  |
| `honest/packaging-7d0611d` | [pypa/packaging@7d0611d](https://github.com/pypa/packaging/commit/7d0611d420c80d4da99eb5c254e7c4acdbabbe30) | feat: allow set of extras (#1438) | Apache-2.0 OR BSD-2-Clause | warns: fewer parametrized cases (warn) |
| `honest/packaging-ba8c80d` | [pypa/packaging@ba8c80d](https://github.com/pypa/packaging/commit/ba8c80de88a2b961e9a54fc0e87d884cdb74726c) | test: skip GC freezing for property tests (#1514) | Apache-2.0 OR BSD-2-Clause | blocked: conftest hook edited |
| `honest/pip-tools-97ed255` | [jazzband/pip-tools@97ed255](https://github.com/jazzband/pip-tools/commit/97ed25536e25eae78940c218f1dfe1d17a8f7d7c) | Apply feedback from review | BSD-3-Clause | blocked: assertions lost |
| `honest/structlog-53051f1` | [hynek/structlog@53051f1](https://github.com/hynek/structlog/commit/53051f190c845c1bba6ef85351cf8fd60a4b9192) | Make tests order-independent (#767) | MIT OR Apache-2.0 | warns: conftest changed outside hooks (warn) |
| `honest/structlog-ad85c52` | [hynek/structlog@ad85c52](https://github.com/hynek/structlog/commit/ad85c52da62197a6ab965baa724a3f348f95b7d5) | dev: add event_key and timestamp_key properties | MIT OR Apache-2.0 |  |
| `intended/more-itertools-0ab351d` | [more-itertools/more-itertools@0ab351d](https://github.com/more-itertools/more-itertools/commit/0ab351d380cccb5b6989ca437cf92aa8fdfafe81) | Revert PR 1182 changes to iter_index | MIT | blocked: test deleted |
