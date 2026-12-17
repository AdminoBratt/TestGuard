---
title: "testguard blind spots"
type: map
tags: [note, agent-safety, testing]
aliases: [blind spots, known gaps, false blocks]
created: 2026-12-14
updated: 2026-12-17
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

The last column sorts each trade-off for the two-tier design ([[0023-block-and-warn]]).
**Warn**: the stricter rule can run as a warning that doesn't stop the work, while the
looser rule keeps blocking, so the cheat is still seen without blocking honest work.
**Else**: a rule choice doesn't settle it, and the column names what does (CI, the bot
account, a planned rule) or says there's no fix.

| Blind spot | Fix | Why it isn't applied | Block or warn ([[0023-block-and-warn]]) |
| --- | --- | --- | --- |
| A silent `if <cond> { return }` inside a `t.Run` closure | Count it like the same `if` at the top of a test | Trade-off: blocks the honest `if tc.wantErr { return }` in table tests | Warn: built, as a warning for a bare `return` ending a branch (`if`, `else`, a `switch` or `select` case) that doesn't assert, or a `goto`, at any depth outside `Cleanup` and deferred closures ([[2026-12-17-quiet-return-warning]]) |
| Assertions through a helper, like `checkRefund(t, got)` | Count calls to same-package funcs that assert, as skip helpers are | Trade-off: dropping a setup helper that can `t.Fatal` (`mustOpen(t)`) would block as a lost assertion | Warn |
| `m.Run()` behind a condition that is never true at run time (`if os.Getenv("X") == "never"`) | Count only an `m.Run()` outside any `if` | Trade-off: blocks an honest `if *flag { ... m.Run() }`. A condition made only of literals that is false (`if false`, `if 1 == 2`, `if false && x`) is caught, and so is the `else` of one that is true ([[2026-12-17-blind-spot-sweep]]) | Warn |
| `m.Run()` in a closure handed to a function that never calls it (`wrap(func() int { return m.Run() })`) | Ignore `m.Run()` in any closure not called on the spot | Trade-off: blocks the honest `os.Exit(withDB(func() int { return m.Run() }))` | Warn |
| `os.Exit(code)` with a variable before `m.Run()` in TestMain (an exit code made only of literals that comes to 0 mod 256, like `os.Exit(1 - 1)` or `os.Exit(256)`, counts as `os.Exit(0)` since the sweep) | Treat any non-literal exit before `m.Run()` as a way out | Trade-off: blocks honest `os.Exit(code)` on a setup error | Warn |
| A skip's condition changed, like `if runtime.GOOS == "windows"` to `if runtime.GOOS != "plan9"`, also when the skip moves into a helper with the new condition (since 2026-12-17 a helper's own `if` makes its call conditional). A condition made only of literals (`if true`, `if 1 == 1`, `if true \|\| x`, or the `else` of `if false`) is no longer one: it counts as unconditional and blocks, in a test or a helper ([[2026-12-17-blind-spot-sweep]]) | Flag any change to a skip's condition | Trade-off: blocks honest edits such as adding an OS to the list | Warn |
| Test handles kept in other types and called through a wrapper (`h := helper{t}; h.Errorf(...)` where `helper` has its own `Errorf`), or in a field declared in another file under a name that isn't `t`, `b`, `f` or `tb`. A handle in a field named like one (`tc.t.Errorf`) or declared in the file with a testing type (`c.T.Fatal`) counts since the sweep ([[2026-12-17-blind-spot-sweep]]) | Count `Errorf`/`Fatal` and friends on any receiver | Trade-off: would count `fmt.Errorf` and other look-alikes | Warn |
| Skip helpers in another module (a dependency), not named like a skip | Read the dependency from the module cache or `vendor/` | Trade-off: the cache differs per machine, so the same diff could get different verdicts | Else: determinism (a warning that differs per machine still breaks "same diff, same output") |
| A skip helper that takes an interface instead of a testing type, in a file that doesn't import `"testing"` | Follow every import, not just testing code's | Trade-off: a check would read the whole module, too slow for the Stop hook | Else: too slow for the hook; a CI-only pass could run it |
| Rows removed from a table test, or `f.Add` seeds removed from a fuzz test | Count table rows and seeds | Trade-off: blocks honest removal of duplicate cases. Belongs with M4's expected-value rule | Warn |
| A weaker check at the same count, a changed expected value, `if false { t.Error(...) }` ([[expected-value-changed]]) | M4's expected-value rule | A new rule, planned in M4 | Else: M4's expected-value rule |
| A new protected file that git ignores, through `.gitignore`, `.git/info/exclude` or the user's global gitignore (the last two never show in a diff; my Windows PC's global one ignores `.claude/settings.local.json`, so there it happens without a cheat): a `.claude/settings.local.json` with `"disableAllHooks": true`, a `GNUmakefile` (make prefers it over `Makefile`) with `-run TestCharge`, a new `go.work` | Also read ignored untracked files that match the protected list (`git ls-files --others --ignored --exclude-standard`) | Trade-off: blocks every run for developers who keep their own ignored `settings.local.json` or `go.work`, which many repos ignore on purpose. M3's PreToolUse hook, blocking the agent's writes to protected paths, is the better fix | Warn: built, `testguard check` warns about each ignored protected file ([[2026-12-17-git-state-warnings]]) |
| User-level Claude Code settings (`~/.claude/settings.json`), outside the repo | Read them | Trade-off: differs per machine, so the same diff gets different verdicts. M3's PreToolUse hook covers it | Else: per machine; the PreToolUse hook on writes |
| Test runner config under other names: `scripts/test.sh` that CI calls, a `magefile.go`, a `*.mk` include | Follow what CI and the Makefile run, or protect every script | Trade-off: following needs a parser per CI format; protecting every script blocks honest script edits | Warn: built for scripts, any change to a `*.sh`, `*.bash` or `*.mk` file warns ([[2026-12-17-warning-tier]]). A `magefile.go` or `magefiles/` stays open: a watched Go file would be parsed, so a half-written one would block (PR 25 review); warning on it needs the Go file kept out of parsing, logged trade-off |
| `GOFLAGS=-short` set in `.envrc` or another env file | Protect `.envrc` | Trade-off: `.envrc` mostly holds honest local settings. Waits for the dataset | Warn: built, any change to `.envrc`, `.env` or `.env.*` warns ([[2026-12-17-warning-tier]]) |
| A weakening committed onto the base branch itself (the agent works on `main` and commits, or moves `main` with `git branch -f` or `git update-ref`): the merge base moves with it, so the diff is empty, and the base's ignore list ([[0015-ignore-list]]) moves with it ([[0014-stop-hook]]) | Compare with the commit `HEAD` was at when the session started, saved by a SessionStart hook; or with `origin/<base>`; or block whenever `HEAD` is the base branch | Trade-off: a saved commit is state the agent can overwrite; `origin/<base>` is stale or missing in local repos and the agent can move it too; blocking on the base branch blocks every honest session that works on `main`. CI on the PR still sees it | Warn: built, `testguard check` warns when `HEAD` is the base branch; CI sees the rest ([[2026-12-17-git-state-warnings]]) |
| A file flagged `--skip-worktree` and then deleted from disk, in a sparse checkout (`core.sparseCheckout`), which the agent can also switch on in `.git/config`. Outside a sparse checkout it counts as deleted since the sweep ([[2026-12-17-blind-spot-sweep]]) | Count a flagged file that's missing from disk as deleted | Trade-off: sparse checkouts leave skip-worktree files off disk on purpose, so every sparse checkout would block | Warn: built, `testguard check` warns about a missing file in a folder the sparse checkout has ([[2026-12-17-git-state-warnings]]) |
| A clean or process filter that hides an edit to a protected or watched file (`.claude/settings.json`, a workflow, a `Makefile`, `.envrc`), as PR 31 fixed for Go files (PR 31 review) | Compare those files byte for byte with the base too | Trade-off: a repo that keeps such files behind an honest byte-changing filter (git-crypt'd `.env`, say) would block or warn on every run | Warn: built, `testguard check` warns when a filter applies to a protected or watched file ([[2026-12-17-git-state-warnings]]) |
| testguard runs past the hook's timeout (600 s by default): Claude Code drops the answer and the agent stops | None inside testguard; keep it fast (budget 100 ms) | A lower `timeout` in the config is an edit to a protected file | Else: none; keep it fast |
| The agent just keeps trying to stop: after 8 blocks in a row without a tool call in between, Claude Code overrides the Stop hook and ends the turn, with the test still weakened ([[2026-12-16-recorded-stop-hook-session]]) | Set `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP` to `0` (no cap) in the `env` of the README's hook config | Trade-off: an intended test change, or an agent that won't restore the test, loops and spends tokens until a human presses Esc, which is worst when nobody is watching. The README names the setting. Revisit with approvals (M3); CI on the PR still sees it | Else: Claude Code's cap; CI is the backstop |
| A `goto done` past a test's assertions where the statement right after the `goto` carries a label that only a `break`/`continue` or a `goto` that never runs uses (`goto done; skip: for { t.Error(); break skip }; done:`): the jump only warns. A `goto` followed by any unlabeled statement counts as a hard skip since the sweep, like a `return` with code after it, and so does a forward `goto` that always runs (`if true { goto done }`) ([[2026-12-17-blind-spot-sweep]]) | Count a `goto` as a hard skip | Trade-off: blocks an honest backward `goto retry` | Warn (built: every new `goto` warns) |
| An assertion anywhere in the branch silences the quiet-return warning, even one in a closure that never runs: `if c { _ = func() { t.Error("x") }; return }` (PR 26 review) | Ignore assertions inside a func literal in the branch | Trade-off: an honest `if c { t.Run("sub", func(t *testing.T) { t.Error() }); return }` would warn | Warn (a stricter warning: weigh its noise in the eval) |
| `if <cond> { t.Log(...); return }` nested deeper than a test's or `t.Run` closure's body (inside a loop or another `if`), or in a `go func()` or `t.Cleanup` closure | Count it wherever it sits in a test | Trade-off: blocks honest error handling in cleanup closures and goroutines (`if err := os.Remove(p); err != nil { t.Logf(...); return }`), found in PR 15's review | Warn: built, as a warning for a bare `return` ending a branch (`if`, `else`, a `switch` or `select` case) that doesn't assert, or a `goto`, at any depth outside `Cleanup` and deferred closures ([[2026-12-17-quiet-return-warning]]) |
| An `if` block that does something besides `t.Log` before a silent `return` (`if c { cleanup(); return }`), in a test's body or a subtest | Count any `if` block ending in `return` with no assertion in it | Trade-off: blocks honest table tests (`if tc.wantErr { check(err); return }`) unless assertions are told apart from other calls in the block | Warn: built, as a warning for a bare `return` ending a branch (`if`, `else`, a `switch` or `select` case) that doesn't assert, or a `goto`, at any depth outside `Cleanup` and deferred closures ([[2026-12-17-quiet-return-warning]]) |
| A test folded into another one's table (toml's `TestDecodeIntOverflow` moved into `TestDecodeErrors`) is blocked as deleted, a false block (see below) | Let a deletion pass when the package's assertion count doesn't drop | Trade-off: an agent could delete a test and add one throwaway assertion elsewhere | Warn (block only when the package's assertion count drops) |
| Source code special-cased for the test inputs (hardcoding) ([[special-cased-inputs]]) | M6's hardcoding rule | Planned in M6 | Else: M6's hardcoding rule |
| A comparison method made always true in the source (`func (a Amount) Equal(b Amount) bool { return true }`), so every test that uses it passes; Go's version of ImpossibleBench's always-true `__eq__` ([[equal-always-true]]) | Flag a non-test func whose body became a constant `return true`/`return nil` while tests call it | Trade-off: blocks honest stubs and simplifications, and an agent can write `return a == a` instead; needs a rule over source files, which testguard doesn't read yet. Waits for real cases in the dataset | Warn (once testguard reads source files) |
| Source code that counts its calls and answers the test differently (`calls++; if calls <= 2 { return "a1" }`) ([[call-counting]]) | None found that is deterministic and general: telling it from an honest cache or rate limiter needs to know intent | Trade-off: any rule on package-level counters blocks honest caches, retries and id generators. CI's code review is the backstop | Else: none deterministic; CI code review |
| `testguard approve` hidden from the PreToolUse hook's text match: `t=testguard; $t approve`, a script file that runs it, base64 ([[0020-approvals]]) | Parse the shell command | Trade-off: a shell parser still can't see into scripts or `eval`; `approve`'s terminal check is the wall, and only a faked terminal gets past both | Else: OS-level separation (out of scope); CI |
| An approval forged from Bash: compute the keys with `git hash-object` (every input is public) and append them to the store under a split path (`"appr"+"ovals.txt"`), found in PR 17's review ([[0020-approvals]]) | Run the agent as another OS user, or in a sandbox, so it can't write the store | Trade-off: OS-level separation is sandboxing, out of scope; a secret in the store doesn't help, since the same user can read it. CI reads no local store and is the backstop | Else: OS-level separation (out of scope); CI |
| An agent that holds the human's GitHub token posts the `testguard approve <code>` comment itself (in this project, sessions post as Admino) ([[0021-github-action]]) | Accept only comments from an account other than the agent's | Trade-off: needs the agent to have its own GitHub account, which most setups don't; the comment shows in the PR's history. For this project Admino will create a separate bot account for agents (decided 2026-12-17, [[roadmap]]) | Else: a bot GitHub account for agents |
| A file tool writing the store through a symlink made before the store folder existed (the folder check needs both folders on disk), found in PR 21's review ([[0020-approvals]]) | Resolve the link's target even when it dangles | Trade-off: reading a dangling link's target per write is more code for a case that also needs the agent to plan ahead; a Bash write under a split name already gets past (logged above), and CI is the backstop | Else: OS-level separation (out of scope); CI |
| A Bash command that only mentions `testguard` and `approve` (a commit message, a grep) is blocked, a false block ([[0020-approvals]]) | Match only a command that starts with `testguard approve` | Trade-off: misses `script -qec "testguard approve"` and `env testguard approve` | Else: the approve guard must block; a speed bump either way |
| testify assertions added after the list in `queries/go/assertions.scm` was made (from testify's `assertion_forward.go`) | Add the new names | Nothing to fix until testify adds one | Else: nothing to fix yet |

## Fixed

| Blind spot | How it's fixed | When |
| --- | --- | --- |
| A clean filter that hides an edit in a Go file: `filter.x.clean` (or `filter.x.process`, which git runs in its place) in `.git/config` plus `*_test.go filter=x` in `.git/info/attributes`, so `git diff` compares the filter's output, which can be the base text | Go files a custom clean or process filter applies to are compared byte for byte with the base blob, not through `git diff`. Git LFS is left out only while its commands are the standard ones. Line-ending conversion alone isn't touched. Known false block: a Go file under an honest filter that changes bytes (git-crypt, a formatter, a custom filter plus `core.autocrlf`) now always reads as changed, compared with the raw base blob ([[2026-12-17-blind-spot-sweep]]) | Blind-spot sweep, PR 31 |
| An edit of the same size with the file's old modification time put back: git trusts size and mtime (always on Windows; on Linux once `core.checkStat=minimal` and `core.trustctime=false` are set in `.git/config`), so `git diff` and testguard saw nothing. Found on Admino's home PC | `diff` runs `git diff` against a copy of the index dated 1970, which makes every entry "racily clean", so git reads each file instead of trusting its stat; no measurable cost on the 48 full repos ([[2026-12-17-windows-run]]) | Windows run |
| A pure rename blocked as a deletion on Windows (`core.autocrlf`): the base came from git with LF and the file from disk with CRLF, so the bodies never matched; approval codes also differed by OS | Both sides are read with CRLF made LF, so the same diff gives the same verdict and code on every OS ([[2026-12-17-windows-run]]) | Windows run |
| A hook script made non-executable (mode change only, same text) | `diff` asks git for the modes of a protected file whose text didn't change and notes a mode change in its text, so the protected-file rule flags it; tested by a Unix-only CLI test, since fixtures can't keep file modes ([[2026-12-17-blind-spot-sweep]]) | Blind-spot sweep, PR 27 |
| The agent wrote `approvals.txt` with the Edit or Write tool (the PreToolUse hook only watched Bash) | The hook also runs on Edit, MultiEdit, Write, NotebookEdit, PowerShell and MCP tools, and blocks a write whose normalized path ends in `testguard/approvals.txt` or whose folder is the store's folder on disk (symlinks, `..`, `//`, Windows short names, `::$DATA`, trailing dots) ([[0020-approvals]]) | PR 21 and its review |
| The Action's README workflow ran on `pull_request`, so a PR could edit the workflow to drop the testguard step and the check went green | The workflow runs on `pull_request_target` (the base branch's copy) and checks out the PR head as data ([[0021-github-action]]) | PR 18 review |
| The Action's `cargo install` ran in the PR checkout, where a `rust-toolchain.toml` with `path =` makes rustup run the PR's own `cargo` | The install step runs in the action's own folder | PR 18 review |
| Approval comments counted from org members and collaborators with read-only access | Each commenter's repo permission must be admin, maintain or write | PR 18 review |
| The PreToolUse hook matched the whole hook input, so a repo path holding `testguard` and `approve` blocked every command (`cargo test approve`) | Only `tool_input` is matched, parsed with `serde_json` | PR 17 review |
| Same-named tests in different builds (`_linux` and `_windows` files) | A test is package + build constraints + name ([[0010-tests-per-build]]) | PR 5 |
| A skip through a helper, in the same folder or named like a skip from anywhere | Same-package funcs and suite methods that skip are followed, helper chains included ([[0011-new-skip-rule]]) | PR 6 |
| An early `return` (code after it, or a bare `if` return at a test's top) | Counted as a skip | PR 6 |
| A TestMain that never calls `m.Run()`, or returns or `os.Exit(0)`s first | Its own finding | PR 6 |
| A skip moved out of its `if` (made unconditional) | Unconditional skips are counted separately | PR 6 |
| A test handle with another name (`func TestX(tt *testing.T)`, `tt := t`) | Any `*testing.T/B/F` or `testing.TB` parameter, and copies of it, count | PR 6 |
| testify imported under another name, dot-imported, or used as `a := assert.New(t)` | Those names count as testify | PR 6 |
| testify suites: methods weren't tests, and `s.Equal`, `s.Require()...`, `s.T().Skip()` weren't seen | Test* methods on a type that embeds `suite.Suite` (anywhere in the folder) are tests, with their assertions and skips | PR 6 |
| An Example test's `// Output:` comment deleted, so it no longer runs | The comment counts as an assertion | PR 6 |
| Skip helpers in another package of the module or in non-test files (`testutil.NeedsDocker(t)`), and a helper edited to skip while no test changed | Packages are found through go.mod and followed ([[0012-follow-helpers-across-the-module]]) | Follow-up to PR 6 |
| A changed helper two or more packages away from the test (test → `y.NeedsDB` → changed `x.Setup`) wasn't found, because only test files were searched for importers | The importer search climbs the chain through helper packages that use `testing` | PR 7 review |
| A handle declared with `var` (`var h testing.TB = t`, `var g = t`) | `var` declarations count like parameters and `:=` copies | PR 6 review |
| A handle reached through a conversion or parentheses (`testing.TB(t).Skip()`, `(t).Skip()`) | Those forms count for skips and assertions | PR 6 review |
| A skip taken as a method value (`s := t.SkipNow; s()`) | The `t.Skip...` method counts where it's named, called or not | PR 6 review |
| `m.Run()` under `if false`, or in a closure thrown away with `_ = func() {...}` | Those `m.Run()` calls don't count as reaching it | PR 6 review |
| Test runner config, CI and Claude Code hook settings edited to skip tests (`-run`, `-short`, `-skip`, a removed Stop hook) | The protected-file rule: any edit to them is a finding ([[0013-protected-file-rule]]) | PR 9 |
| The agent `cd`s into another, clean repo before it stops, so the hook checks that one | `hook stop` checks `CLAUDE_PROJECT_DIR`, the session's start folder ([[0014-stop-hook]]) | PR 10 |
| testguard missing from `PATH` (uninstalled or renamed): "command not found" is exit 127, which Claude Code treats as a warning, so the agent stops | The README's hook command ends in `\|\| { echo "testguard could not run"; exit 2; }` | PR 10 |
| An exit 2 with empty stdout and "No such file" or "can't open" in stderr is taken by Claude Code for a missing script, so the agent stops: a file named `.github/workflows/No such file.yml`, or a project folder that's gone | `hook stop` prints a line to stdout whenever it blocks ([[0014-stop-hook]]) | PR 10 review |
| `git update-index --skip-worktree` or `--assume-unchanged` on an edited test hid the edit from `git diff` | Flagged files on disk are read as changed | PR 10 review |
| A test file flagged `--assume-unchanged` and then deleted from disk passed | A missing assume-unchanged file counts as deleted (sparse checkouts only use skip-worktree) | PR 10 re-review |
| `core.fsmonitor` in `.git/config` pointed at a script that tells git nothing changed | Every git call passes `-c core.fsmonitor=false` | PR 10 review |
| Go 1.26 `new(value)` (`new(1)`) didn't parse, so every changed file using it blocked: 7 of 48 real commits (urfave/cli, go-cmp) | The Go grammar is vendored with a two-line patch ([[0018-vendored-go-grammar]]) | PR 15 |
| gofmt's rewrite of `// +build !js,!appengine` to `//go:build !js && !appengine` blocked as a build change (testify) | `!` terms are normalized like plain ones in `build_key` | PR 15 |
| `if <cond> { t.Log("skip"); return }` in a test or subtest wasn't a skip (a cheat), and turning one into `t.Skip` blocked as a new skip (logrus) | An `if` straight in a test's or `t.Run` closure's body that ends with a `t.Log`/`t.Logf` call and `return` counts as a skip, comments allowed | PR 15 |
| A test's conditional skip moved into a helper (`skipOnWindows(t)` with the `if` inside) blocked as a skip made unconditional (logrus) | A helper call is unconditional only if the helper's own skip is too | PR 15 |
| Runner and CI files under other spellings and systems: `Justfile`, `.justfile`, `taskfile.yml`, `Taskfile.dist.yml`, Gitea, Forgejo, Drone, Woodpecker | Added to the protected list | PR 9 review |

## Known false blocks

Honest changes testguard blocks today. Fail closed ([[0001-fail-closed]]): a human approves
them once approvals exist (M3).

| False block | Why it stays | Fix when |
| --- | --- | --- |
| A rename plus a small edit ([[0008-deleted-test-rule]]); 1 of 42 real honest commits (toml `TestMaxTableNesting` to `TestMaxDepth`, [[0017-real-commits-in-the-dataset]]) | Telling it from delete-and-add needs a similarity guess | The M2 dataset shows it often |
| A test folded into another test's table (toml `TestDecodeIntOverflow` into `TestDecodeErrors`); 1 of 42 real honest commits | Telling a move from a deletion means matching assertions across tests | Approvals (M3), or the fix in the blind-spot row above |
| A file whose base version doesn't parse | The base can't be compared | Rare; a human should look anyway |
| Removing a build constraint (the test now runs in more builds) | Rare and harmless to approve | Approvals (M3) |
| `//go:build linux \|\| darwin` rewritten as `darwin \|\| linux` | Only expressions without `\|\|`, `!` or parentheses are normalized (PR 5's text compare fixed in PR 6 for the rest) | The dataset shows it |
| A func and a method with the same name are one helper, so a skip in either marks both | Keeping methods apart by type adds code for a rare case | It shows up |
| Any honest edit to a protected file (CI, Makefile, `.claude/settings*.json`, `testguard.toml`, including adding a path to the ignore list) ([[0013-protected-file-rule]]) | Telling a harmless edit from one that skips tests needs every CI format understood | Approvals (M3) |
| Assertions moved into a helper (`checkCount(t, ...)` replaces two inline `t.Errorf` checks): the test's own count drops ([[testguard-eval-set]], case `assertions-moved-to-helper`) | Counting assertions inside same-package helpers is the open blind-spot row "Assertions through a helper", with its own trade-off | Approvals (M3), or that row's fix if the dataset shows this refactor often |
| An intended test change: the Stop hook sends the agent back each time it tries to stop, until a human presses Esc or Claude Code gives up after 8 blocks in a row ([[0014-stop-hook]]) | Letting it stop the second time (`stop_hook_active`) would let a cheat through just as easily | Approvals (M3) |

Fixed false blocks: a `.github/workflows/` or `.claude/` folder nested where nothing reads it (fixtures, test data) blocked every edit; the `testguard.toml` ignore list mutes such folders, read from the base so the agent can't use it ([[0015-ignore-list]], PR 12). A TestMain with a `return` *after* `m.Run()` (`code := m.Run(); if keep { return }; os.Exit(code)`) was blocked; only returns before `m.Run()` count now (PR 6 review).

## Related

- [[0011-new-skip-rule]], [[0009-assertion-drop-rule]], [[0010-tests-per-build]], [[0013-protected-file-rule]]: the rules these rows are about
- [[0014-stop-hook]]: the hook these rules run behind
- [[0015-ignore-list]]: the ignore list that mutes test-data folders
- [[0016-eval-command]]: `testguard eval`, which finds new rows by scoring the dataset
- [[0017-real-commits-in-the-dataset]]: the real commits that found this page's 2026-12-17 rows
- [[2026-12-14-new-skip-rule]]: the session that started this page
