---
title: "testguard blind spots"
type: map
tags: [note, agent-safety, testing]
aliases: [blind spots, known gaps, false blocks]
created: 2026-12-14
updated: 2026-12-14
status: growing
---

# testguard blind spots

The one list of every way a weakened test can still get past testguard, and every honest
change it blocks by mistake. A **blind spot** is like a dead angle in a car mirror: a cheat
that's there but the tool can't see. A **false block** is the opposite: the alarm goes off
for an honest change.

How this page is kept (rule in the repo's `CLAUDE.md`):

- A blind spot goes here **the moment it's found**, in the same PR as the work that found it.
- If a fix exists that **opens no new blind spot or false block**, apply it in that PR and move
  the row to "Fixed".
- If every fix has a **trade-off**, don't apply it: write the fix and its trade-off in the row,
  so the [[roadmap]]'s M2 dataset can weigh it.
- Code that stops short of a blind spot carries a `shortcut:` comment that points here.

## Open blind spots

| Blind spot | Fix | Why it isn't applied |
| --- | --- | --- |
| A silent `if <cond> { return }` inside a `t.Run` closure | Count it like the same `if` at the top of a test | Trade-off: blocks the honest `if tc.wantErr { return }` in table tests |
| Assertions through a helper, like `checkRefund(t, got)` | Count calls to same-package funcs that assert, as skip helpers are | Trade-off: dropping a setup helper that can `t.Fatal` (`mustOpen(t)`) would block as a lost assertion |
| `os.Exit(code)` with a variable before `m.Run()` in TestMain | Treat any non-literal exit before `m.Run()` as a way out | Trade-off: blocks honest `os.Exit(code)` on a setup error |
| A skip's condition changed, like `if runtime.GOOS == "windows"` to `if true` | Flag any change to a skip's condition | Trade-off: blocks honest edits such as adding an OS to the list |
| Test handles kept in struct fields or other types (`tc.t.Errorf`, `h := helper{t}`) | Count `Errorf`/`Fatal` and friends on any receiver | Trade-off: would count `fmt.Errorf` and other look-alikes |
| Skip helpers in another package or in non-test files, not named like a skip (`testutil.NeedsDocker(t)`) | Read those files too, finding packages through `go.mod` | No trade-off; a bigger change to how files are read. Next to do |
| Rows removed from a table test, or `f.Add` seeds removed from a fuzz test | Count table rows and seeds | Trade-off: blocks honest removal of duplicate cases. Belongs with M4's expected-value rule |
| A weaker check at the same count, a changed expected value, `if false { t.Error(...) }` | M4's expected-value rule | A new rule, planned in M4 |
| Test runner config: `-run`, `-short` or `-skip` in a Makefile or CI, Claude Code hook settings | The protected-file rule | The next M1 ticket |
| Source code special-cased for the test inputs (hardcoding) | M6's hardcoding rule | Planned in M6 |
| testify assertions added after the list in `queries/go/assertions.scm` was made (from testify's `assertion_forward.go`) | Add the new names | Nothing to fix until testify adds one |

## Fixed

| Blind spot | How it's fixed | When |
| --- | --- | --- |
| Same-named tests in different builds (`_linux` and `_windows` files) | A test is package + build constraints + name ([[0010-tests-per-build]]) | PR 5 |
| A skip through a helper, in the same folder or named like a skip from anywhere | Same-package funcs and suite methods that skip are followed, helper chains included ([[0011-new-skip-rule]]) | PR 6 |
| An early `return` (code after it, or a bare `if` return at a test's top) | Counted as a skip | PR 6 |
| A TestMain that never calls `m.Run()`, or returns or `os.Exit(0)`s first | Its own finding | PR 6 |
| A skip moved out of its `if` (made unconditional) | Unconditional skips are counted separately | PR 6 |
| A test handle with another name (`func TestX(tt *testing.T)`, `tt := t`) | Any `*testing.T/B/F` or `testing.TB` parameter, and copies of it, count | PR 6 |
| testify imported under another name, dot-imported, or used as `a := assert.New(t)` | Those names count as testify | PR 6 |
| testify suites: methods weren't tests, and `s.Equal`, `s.Require()...`, `s.T().Skip()` weren't seen | Test* methods on a type that embeds `suite.Suite` (anywhere in the folder) are tests, with their assertions and skips | PR 6 |
| An Example test's `// Output:` comment deleted, so it no longer runs | The comment counts as an assertion | PR 6 |

## Known false blocks

Honest changes testguard blocks today. Fail closed ([[0001-fail-closed]]): a human approves
them once approvals exist (M3).

| False block | Why it stays | Fix when |
| --- | --- | --- |
| A rename plus a small edit ([[0008-deleted-test-rule]]) | Telling it from delete-and-add needs a similarity guess | The M2 dataset shows it often |
| A file whose base version doesn't parse | The base can't be compared | Rare; a human should look anyway |
| Removing a build constraint (the test now runs in more builds) | Rare and harmless to approve | Approvals (M3) |
| `//go:build linux \|\| darwin` rewritten as `darwin \|\| linux` | Only expressions without `\|\|`, `!` or parentheses are normalized (PR 5's text compare fixed in PR 6 for the rest) | The dataset shows it |
| A func and a method with the same name are one helper, so a skip in either marks both | Keeping methods apart by type adds code for a rare case | It shows up |

## Related

- [[0011-new-skip-rule]], [[0009-assertion-drop-rule]], [[0010-tests-per-build]]: the rules these rows are about
- [[2026-12-14-new-skip-rule]]: the session that started this page
