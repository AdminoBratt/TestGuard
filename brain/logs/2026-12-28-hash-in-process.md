---
title: 2026-12-28 hash in process
type: log
tags: [note, software-engineering]
date: 2026-12-28
created: 2026-12-28
updated: 2026-12-28
status: seed
---

# 2026-12-28 hash in process

## Goal

Speed up commits that remove many tests (Admino approved the speed fix, 2026-12-28).

## What was done

- Applied the research prototype: `approvals::hash` uses `gix::objs::compute_hash` ([[0069-hash-in-process]]). Added a test that the hash of `hello\n` equals git's.
- `cargo test`: all pass except `a_clean_filter_cant_hide_a_python_edit`, which fails with and without the change in the cloud container (its `git` is a wrapper script).
- Not run here: the Windows job, `testguard eval`, the 48-repo hook timing.

## Next steps

- Time on the Windows PC (expected saving about 25 ms per finding, inferred from [[0033-gitoxide-in-the-hook-path]]).
- Second slow spot: `python::classes` is quadratic in the classes of one file (2,000 / 4,000 / 8,000 classes: 0.49 / 1.61 / 4.34 s); not part of this change.
- The 156-second commit is still unexplained.
