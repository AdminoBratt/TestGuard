---
title: 2026-12-17 Windows run
type: log
tags: [note, agent-safety, testing]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 Windows run

## Goal

M2's plain-machine timing: run `scripts/hook_time.py` on Admino's home PC instead of the cloud
container, whose `git` wrapper skews times ([[0019-hook-speed]]).

## What was done

- Timed on Windows 10 Home, AMD Ryzen 5 3600X (6 cores), 16 GB, Git 2.47.1, Defender
  real-time protection on: **median 344 ms, slowest 715 ms** over the 48 full repos (best of
  3 per commit, process start included). Two runs agreed within 10 ms.
- One trivial git call there costs about 25 ms, nearly all process start, so the hook's time
  is mostly its count of git calls. The 100 ms budget needs fewer calls on Windows.
- The eval scored differently there: held 5 of 6 and blocked 4 of 47 (Linux: 6 of 6, 3 of
  47). Two causes, both real bugs outside the eval too:
  - **Missed edits (bypass).** Git skips a file whose size and modification time match the
    index. The eval's copy kept old times, so `zap-f09e79e`'s workflow edit (same size) was
    never seen; by hand, renaming `TestA` to `testA` and putting the old time back made
    testguard exit 0. Windows always trusts size and time; Linux does once `.git/config` sets
    `core.checkStat=minimal` and `core.trustctime=false`, which an agent can write. Fix: the
    diff runs against a copy of the index dated 1970, so git treats every entry as "racily
    clean" and reads the file. No measurable cost on the 48 full repos (median 115 vs 116 ms
    in the container).
  - **Line ends (false block).** With `core.autocrlf`, git stores LF and the checkout has
    CRLF; testguard read the base from git and the file from disk, so `rename-test`'s pure
    rename never matched and read as a deletion. Approval codes differed by OS for the same
    reason. Fix: both sides are read with CRLF made LF.
  - Review (PR 36): reading CRLF as LF would hide a hook script converted to CRLF, so a
    protected file git lists whose text is equal but whose bytes differ gets a
    `[line endings changed]` note, as a mode change does. The index copy sits beside the real
    index (opened with `create_new`, so a planted symlink isn't followed), not in `/tmp`.
- New CLI tests: `an_edit_with_its_old_mtime_put_back_is_still_seen`,
  `windows_line_ends_change_no_verdict`. Both fail without the fix.

- Fewer git calls (PR 38): base files come from one `git cat-file --batch` process instead of
  one `git show` each, the filter and sparse settings from one `git config --get-regexp`, and
  untracked and skip-worktree files from one `ls-files -v`. Git processes per hook run:
  zap 24 to 8, chi 12 to 6, cobra 20 to 9. The cloud time doesn't move (median 113-129 ms
  either way, since a Linux git call costs about 2 ms); the gain is on Windows: median
  433 ms to 315 ms, slowest 800 ms to 555 ms, with identical output on all 48 commits.

- Windows check of PR 36 and PR 38 (PR 39): the eval matches Linux. Two CLI tests failed only
  on Windows. One test repo inherited `core.autocrlf=true`, so the test repos now set it to
  false. The other set `XDG_DATA_HOME`, while Windows reads `APPDATA`, so the test now sets
  both. A false block in `autocrlf=true` (an untouched assume-unchanged hook script) is fixed
  by comparing `git hash-object` with the base blob. Hook time for PR 36 was 423 ms median vs
  349 ms on main.

- Windows check of PR 36 and PR 38 (PR 39): the eval matches Linux. Two CLI tests failed only
  on Windows. One test repo inherited `core.autocrlf=true`, so the test repos now set it to
  false. The other set `XDG_DATA_HOME`, while Windows reads `APPDATA`, so the test now sets
  both. A false block in `autocrlf=true` (an untouched assume-unchanged hook script) is fixed
  by comparing `git hash-object` with the base blob. Hook time for PR 36 was 423 ms median vs
  349 ms on main.

## Decisions (and why)

- A dated index copy instead of a fresh index from `HEAD`: a fresh one would lose staged new
  files, and the copy keeps every other index flag (skip-worktree, intent-to-add).
- Normalize line ends instead of adding a `.gitattributes`: that would fix only this repo's
  eval, not users' repos.

## Next steps

- Done: the PR 38 number is on the [[roadmap]] as part of the M2 baseline
  ([[2026-12-17-python-focus]]).

## Connections

- [[0019-hook-speed]]: the cloud timing this complements
- [[blind-spots]]: both bugs are logged as fixed rows
