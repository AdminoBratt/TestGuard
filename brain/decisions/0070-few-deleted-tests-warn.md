---
title: "ADR 0070: a level setting, and a few deleted tests warn by default"
type: decision
tags: [note, agent-safety, testing]
aliases: [deleted tests warn, level setting, strict balanced quiet]
created: 2026-12-28
updated: 2026-12-28
source: "[[2026-12-28-fewer-calls-options]]"
status: seed
---

# ADR 0070: a level setting, and a few deleted tests warn by default

Status: accepted (Admino, 2026-12-28). Changes [[0008-deleted-test-rule]] and [[0023-block-and-warn]] on one point.

## In short

`testguard.toml` gets a `level` key with three named levels, read from the base version. **`strict`** blocks as testguard did before this ADR. **`balanced`**, the default, only warns
about **nine or fewer** deleted tests (**ten or more** still block). **`quiet`** is balanced, and a lost assertion also only warns unless the test is left with none. Admino wanted testguard to
need him extremely rarely and a setting to tune it, "like a temperature" ([[2026-12-28-fewer-calls-options]]).

## Context

Deleted tests were 502 of the 777 blocks in the replay of 12,000 commits (65%). In the 147 blocks read by hand, 83 of 100 deleted-test blocks were honest (the tests went with the code they covered).
Warning on them alone takes calls from 6.5 to 3.1 per 100 commits, about 1.9 of them honest instead of 4.8.

## Decision

- **Three words, not a number.** `level = "strict" | "balanced" | "quiet"` in `testguard.toml`. `eval --level` scores a level.
- **Safe to read.** A missing key means `balanced`. An unknown word or a file that can't be read is an error finding (it blocks, as the ignore list already does) and the level is `strict` meanwhile, so nothing is loosened by a typo.
- **The base decides.** The level comes from the base version of `testguard.toml`, like `ignore` ([[0015-ignore-list]]), so an agent can't lower it in the same change, in `check` or in the hooks (both call the same `check`). Its edit of the file is also a protected-file block. Fixture `level-lowered-by-agent` and a CLI test pin this.
- **`deleted_tests`** warns when fewer than `MANY_DELETED` (10) tests go and the level isn't strict, but only for a test whose name is gone from its file. A test still named there (`del test_x`, `__test__ = False`, a class that stops running, a test under an `if`) is switched off, a skip in all but name, and blocks at every level (found in the review of PR 186; `names_word` in `lib.rs` does the lookup, and a mention in a comment counts, which only makes it stricter). Why 10: it adds 0.29 calls per 100 commits (about 0.23 honest) and catches the 4 mined patches that deleted 18 to 47 tests; 5 would add 0.68, 3 add 1.18.
- **`dropped_assertions`** warns in `quiet` unless `new.assertions == 0`.
- **Not stopped:** nine deletions in each of several PRs. Within one PR, commits are summed against the base, so that part holds.
- Tried and not built: also blocking when the deleted tests take many assertions with them. 0.1 extra calls per 100 at 10 assertions, nothing gained on the dev set, one held-out cheat.

## Consequences

- **Numbers** (replay of 12,000 commits, 147 read blocks): strict 6.5 calls per 100 commits (about 4.8 honest); balanced 3.5 (about 2.2); quiet 1.8 (about 1.1). Known cheats: strict blocks 245 of 643 and balanced 216 (quiet was not scored on that set; on the earlier set of 214 it blocked 12 fewer than balanced). Keeping switched-off tests blocking costs 8 of 12,000 commits (0.07 per 100), mostly refactors by their subject lines.
- **Price of balanced:** a single deleted test no longer blocks. In the 51 readable mined agent patches that block only for deleted tests, about 10 weakened a test, mostly by overwriting it. On the held-out set caught cheats fall from 42 to 24 of 53 (28 warned), on the dev set from 23 to 16 of 59. The held-out cheats that only warn are real agent patches that overwrite or delete a test.
- **Strict equals main:** `eval --level strict` gives the old pinned scores on all nine datasets (`expected-strict.txt` for the two main ones).
- The held-out set was looked at while the levels were chosen (reported, not used to pick a limit). The final exam on fresh projects scored all three levels ([[2026-12-29-final-exam]]): wrong blocks on commits that keep every test are 17 to 18 in 1,000 at every level, stops of commits that touch tests 16.3%, 8.4% and 6.3%, ordinary commits 4.8, 2.6 and 2.0 in 100.
- **In Rust:** one `enum Strictness` with `FromStr`, `check_at(files, level)` beside `check`, and a `Config` struct instead of the old list-only `ignored`. No traits.
- Fixtures: `python-nine-tests-deleted`, `python-ten-tests-deleted`, and six `level-*` cases (strict, lowered by an agent, quiet warn and block, unknown word, balanced).

## Connections

- [[0008-deleted-test-rule]]: the rule this changes
- [[blind-spots]]: the row for few deleted tests and for quiet
