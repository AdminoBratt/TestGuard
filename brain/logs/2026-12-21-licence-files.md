---
title: 2026-12-21 Licence files for the held-out set
type: log
tags: [note, knowledge-management]
date: 2026-12-21
created: 2026-12-21
updated: 2026-12-21
status: seed
---

# 2026-12-21 Licence files for the held-out set

## Goal

The held-out Python set (`tests/dataset-python-heldout/SOURCES.md`) says every project's licence
is in `licenses/`, but matplotlib, scikit-learn and seaborn had cases and no licence file.

## What was done

- Added `matplotlib.txt` (its PSF-based licence), `scikit-learn.txt` and `seaborn.txt` (both
  BSD-3-Clause), copied from each project's default branch.

## Next steps

- Label more mined cheats to grow the eval (the other item of this batch).

## Connections

- [[2026-12-20-held-out-eval]]: the set these licences belong to
