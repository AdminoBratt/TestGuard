---
title: 2026-12-17 Python focus
type: log
tags: [note, agent-safety, testing]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 Python focus

## Goal

Close M2 with the Go baseline, and reorder the plan after two decisions by Admino: real
cheating data comes from public agent work instead of his own sessions, and Python becomes the
main focus now instead of after M4.

## What was done

- Wrote the Go baseline on the [[roadmap]]: 3 of 7 cheats caught, 6 of 6 intended changes
  held, 3 of 47 honest diffs blocked. Hook time median about 115 ms in the cloud and 315 ms
  on the Windows home PC after PR 38 ([[2026-12-17-windows-run]]). M2 is done.
- Moved M5 (Python) ahead of M4 and the rest of M3, and put those on hold.
- Gave M5 a plan of four PRs and a data plan, and added "Python has its own numbers" to its
  done-when.

- M5 step 1: `src/python.rs` and `queries/python/tests.scm` find pytest and unittest tests,
  named by pytest node id with the file, and the deleted-test rule runs on them unchanged
  ([[0025-python-test-identity]]). `tests/dataset-python/` scores Python on its own: 1 of 2
  cheats caught (the skip case waits on the skip rule, [[skip-added-to-failing-tests]]),
  0 of 2 honest blocked. Go's score didn't move.

- M5 step 2: Python config ([[0026-python-protected-parts]]). `pytest.ini`, `tox.ini`,
  `noxfile.py` and `pytest.py` are protected whole; in `conftest.py`, `pyproject.toml` and
  `setup.cfg` only the part that picks the tests blocks, and any other conftest edit warns.
  Python score: 3 of 4 cheats caught ([[pytest-config-hides-test]]), 0 of 3 honest blocked,
  1 warned.

- M5 step 3: Python assertions ([[0027-python-assertions]]): `assert`, calls named
  `assert*` or `fail`, and `pytest.raises`/`warns`. Python score: 4 of 5 cheats caught
  ([[assertion-commented-out]]), 0 of 3 honest blocked. The empty-def shadow gap is fixed.

## Decisions (and why)

- **Real cheating data from public sources, not my own sessions.** A search of public data
  (2026-12-17) found no ready-made dataset of cheating diffs. Two studies put cheating at about
  0.3% of agent PRs, so it is rare. The fastest route is to run testguard over real agent PRs
  and benchmark patches and to label its hits by hand. The same run gives honest cases for the
  false-block rate.
- **Python first.** Most of that public data is Python: SWE-bench Verified agent patches,
  AIDev's agent PRs, and the published cases (a commented-out assertion, `@unittest.skip` on
  failing tests). Hunting data for Python while the rules exist only for Go would waste the
  hunt. Go's score stays pinned in CI, so holding the Go work costs no regressions.
- **Licenses:** CC-BY and MIT data can be cut into the dataset with credit in
  `tests/dataset/SOURCES.md`. Share-alike data (TRACE, rh-bench) is only used as a local check
  and is never copied into the repo.
- **Windows speed:** not chased further for now. Four git calls fill the 100 ms budget on
  Windows, and the catch rate matters more.

## Open questions / next steps

- Session ended here (Admino, 2026-12-17 evening). PRs 40, 41 and 42 merged.
- 2026-12-18: Admino said continue. The Python assertion-drop rule (step 3 above) opened as a PR.
  Next: the Python skip rule, which also takes the autouse fixture that skips.
- Then the data: mine SWE-bench Verified agent patches (on GitHub, cloud is fine) and AIDev's
  agent PRs (hosted where the cloud can't reach, so on the home PC), label the hits by hand.
- For Admino: a bot GitHub account for agents, and `testguard` as a required check.

## Connections

- [[0022-python-second-language]]: the language choice this moves forward
- [[testguard-eval-set]]: the dataset that gets a Python half
