---
title: 2026-12-31 conditional checks probe
type: log
tags: [note, agent-safety, testing]
date: 2026-12-31
created: 2026-12-31
updated: 2026-12-31
status: seed
---

# 2026-12-31 conditional checks probe

## Goal

Blood (a language, anomalyco/blood) lints "a test that can pass without checking anything: every check sits in a branch some run skips" (`ConditionalAssert`). Does testguard see that cheat when it is an *edit* of a test? Probe it, change no rules (the 400-PR results come first).

## What was done

- Built `main` (`419793c`), default level (`balanced`), one test `assert result == 5`, then 12 edits in a throwaway repo.
- Counted how often honest history moves every check under a branch, on 10 PyPI repos (click, requests, flask, httpx, rich, attrs, pluggy, packaging, jinja, tox), 6,467 commits that touch tests, with a small Python `ast` scan. It is not testguard's parser.

| Edit to the check | testguard |
| --- | --- |
| `if 1 == 2:` / `if False:` / `while 0:` / `for r in []:` | blocks: lost assertions |
| `return` before the check, or `if result != 5: return` | blocks: gained skips |
| `if os.environ.get('STRICT'):` | silent |
| `if sys.platform == 'win32':` | silent |
| `if result:` | silent |
| `for r in [x for x in range(3) if x > 5]:` / `for r in str(result)[3:]:` | silent |
| two plain asserts (control) | silent, right |

- Silent forms go on [[blind-spots]] with the fix and its cost.

## Decisions (and why)

- **No rule change.** The plain fix would fire on 16 commits in 6,467; I read 4 and all 4 are honest (a loop over services, `if PY2/else` with a check in both, a rewrite, a test put under `if sys.version_info`). The other 12 are unread, so the cost is not yet known. Admino wants the 400-PR round first.
- The scan counted `if`, `while` and loops over a call; it is a rough size, not an exam score.

## Open questions / next steps

1. After the 400-PR round: build the warn rule (environment, `sys`, `platform`, or the test's own result in the condition) with fixtures, and re-measure on the exam commits.

## Connections

- [[blind-spots]]
- [[0051-tests-that-lose-their-call]], [[0037-weakened-checks]]
