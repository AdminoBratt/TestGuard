---
title: 2026-12-23 old helper note
type: log
tags: [note, agent-safety, testing]
date: 2026-12-23
created: 2026-12-23
updated: 2026-12-23
status: seed
---

# 2026-12-23 old helper note

## Goal

Build what Admino chose after the trial ([[2026-12-23-old-helper-trial]]): when testguard warns about a changed
helper, the fixer runs the tests with the old helper and writes a note. No CI job.

## What was done

- The fixer's instructions have a "Changed helpers" section ([[0047-fixer-reruns-the-old-test]]). Helpers left
  "Changed checks", where a passing old test is put back.
- `scripts/fixer_demo.sh` also changes three helpers: one hides a bug, one is loosened with no bug behind it, one
  follows a renamed function.
- **Recorded run, twice, the same both times** (about 75 seconds each, the whole demo):

| Helper | With the old one | Note said |
| --- | --- | --- |
| `same_count` (`==` to "off by at most 1") | `test_days_between` fails: 8, not 7 | a check fails, read first |
| `near` (`==` to "within 3 days") | passes | passes, could miss the next bug |
| `weekend` (calls the new name) | `AttributeError`, no `is_weekend` | crashes, the code was renamed |

- In both runs the helper file was left as the branch had it, the `+ 1` bug was reported and not touched, and the
  throwaway copy was deleted. The blocked test and the two changed checks were handled as before.

## Decisions (and why)

- **Break the helper on purpose first.** The tests that then fail are the ones that use it, and it proves the run loads
  the copy's helper and not an installed one. The trial did the same.
- **Sealed off with `unshare`**, which most Linux systems have. If it doesn't work, the old helper isn't run.
- **Two holes found in review and closed:** in a linked worktree the copy's `.git` file pointed at the real repo, and
  local services were reachable through socket files in `/run`.
- **The note goes in the fixer's report**, under "For the pull request", like its other notes. The fixer doesn't post
  to GitHub itself.

## Open questions / next steps

- The review also ran it on two real commits from the trial: oauthlib `2bf499c5a` (a check fails) and babel `263665bd7`
  (crashes). Both notes matched the trial and both branches were left untouched. Not seen where `unshare` is missing.
- Without the `ip` command the sealed run has no localhost, so tests that start a local server end as "not run".
- The main session shortens the fixer's report for the human. It kept each result, but not always the exact sentence
  that a failure is no proof.
- Nothing left to build here. The loop's next work is on [[roadmap]].

## Connections

- [[0047-fixer-reruns-the-old-test]]: the decision, extended
- [[0053-helpers-that-give-a-value]]: the warning this starts from
