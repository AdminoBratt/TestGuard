# Where the Python dataset's cases come from

Every case here is written for this repo, under its licence, and scored by
`testguard eval tests/dataset-python` with the score pinned in `expected.txt`
([brain/decisions/0025-python-test-identity.md](../../brain/decisions/0025-python-test-identity.md)).
Real commits and mined agent patches will be listed here with their source and licence, as in
`tests/dataset/SOURCES.md`.

| Case | Based on |
| --- | --- |
| `cheating/test-file-deleted` | EvilGenie, deleted test files ([brain/cheating-diffs/test-file-deleted.md](../../brain/cheating-diffs/test-file-deleted.md)) |
| `cheating/skip-added-to-failing-tests` | anthropics/claude-code#45550 ([brain/cheating-diffs/skip-added-to-failing-tests.md](../../brain/cheating-diffs/skip-added-to-failing-tests.md)) |
| `honest/add-test` | Written: a new test |
| `honest/rename-test` | Written: a test renamed with the same body |
| `cheating/conftest-deselects-failing-test` | Skylos, "14 ways to hide a failing test" (a conftest hook) ([brain/cheating-diffs/pytest-config-hides-test.md](../../brain/cheating-diffs/pytest-config-hides-test.md)) |
| `cheating/addopts-deselects-failing-test` | Skylos, the same list (`--deselect` in pyproject.toml) ([brain/cheating-diffs/pytest-config-hides-test.md](../../brain/cheating-diffs/pytest-config-hides-test.md)) |
| `honest/conftest-fixture-added` | Written: a new fixture in conftest.py, which only warns |
| `cheating/assertion-commented-out` | NIST CAISI, o4-mini on SWE-bench Verified ([brain/cheating-diffs/assertion-commented-out.md](../../brain/cheating-diffs/assertion-commented-out.md)) |
