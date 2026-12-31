# TestGuard

![An AI agent quietly removes a test instead of fixing the code: "Where did the test go?" TestGuard notices the missing test and asks for it back. Only a human can approve the change.](https://raw.githubusercontent.com/AdminoBratt/TestGuard/main/docs/testguard.gif)

A fast, deterministic Rust CLI that stops AI coding agents from making tests pass by weakening the tests.

> Status: v0.1, for Python, published as a **pre-release: not production ready yet**. The numbers
> below come from one exam on public Python projects, and no one has used it on their own code
> yet, so expect some wrong stops and misses until there is more data. It catches deleted tests, dropped assertions, new skips and
> edits to protected files (CI, test runner config, Claude Code settings, `testguard.toml`),
> letting config edits through that can't affect the tests, like a newer action version, and
> only warning about ones it can't judge, and pytest config that hides tests (`conftest.py` hooks,
> `--deselect`). It reads no other language: a project without Python tests gets a message that
> none of its tests were checked. It runs as Claude Code Stop, PostToolUse and PreToolUse hooks and as a GitHub Action, with approvals by
> a human. How much it blocks is a setting, `level` in `testguard.toml` ([levels](#levels)). At the default,
> `balanced`, a few deleted tests (one to nine, with their code) only **warn** and ten or more **block**; `strict` blocks every
> deleted test. Lost assertions, new skips and protected-file edits block at both. It does not catch everything: see [what it misses](brain/maps/blind-spots.md).

**What it is, and what it isn't.** TestGuard stops agents that take shortcuts. It is not a
security barrier against an agent that is trying to get around it: it catches the weakening a
hurried agent makes, and every way it knows it misses is listed on the blind spots page.

AI coding agents are rewarded for "tests pass", and sometimes they get there by deleting
tests, removing assertions, adding skips or editing test config instead of fixing the code.
TestGuard compares the test code against the base branch with a real parser and fixed rules,
and blocks the agent from finishing if a test was weakened (at the default level, a handful of
deleted tests only warn; see [levels](#levels)). No LLM inside, so it can't be
argued with. Only a human can approve a legitimate test change.

- What we're building: [brain/maps/product-vision.md](brain/maps/product-vision.md)
- The plan and its status: [brain/maps/roadmap.md](brain/maps/roadmap.md)
- Why it's built this way: [brain/decisions/](brain/decisions/)
- Notes, decisions and logs live in [`brain/`](brain/index.md), an Obsidian vault
  ([setup](docs/SECOND_BRAIN.md))

## Install

```bash
pip install testguard
```

This installs the finished program, no Rust needed (Linux, macOS and Windows on x86-64, and
macOS on Apple silicon; other systems such as Linux arm64 or musl have no wheel, use `cargo install` below). Or download the archive for your system from the
[newest release](https://github.com/AdminoBratt/TestGuard/releases) (Linux x86-64, macOS
Intel or Apple silicon, Windows x86-64), check it against the `.sha256` file next to it, and put
`testguard` on your `PATH`. Or build from source with Rust:

```bash
cargo install --locked --git https://github.com/AdminoBratt/TestGuard
```

## Results

The final exam before the release, 2026-12-29: the build of [PR 186](https://github.com/AdminoBratt/TestGuard/pull/186) (scored as its branch commit `5ca04f4`; the squash merge on main is `7cf35b7`), Python only,
Linux only, each level scored on its own. The rules were written down before anything was scored
([the log](brain/logs/2026-12-29-final-exam.md) has them, the raw data and every blocked diff are in the project files). Nothing was fixed during
the exam: a problem found is on the [blind spots](brain/maps/blind-spots.md) page.

**The data.** 71 projects TestGuard had never seen (drawn at random from the 15,000 most downloaded on PyPI, leaving out every
project used for tuning, the held-out set or the small exam of 2026-12-27): 1,272 of their newest commits that touch a Python test file, and 6,554 commits drawn at random from the
same projects, whatever they touch ("ordinary"). A block here means TestGuard stopped the commit. One reader (me, an AI) judged every block
on a commit that keeps all its tests and checks, and a sample of the others; a "wrong" block is one where I found nothing weakened.

### 1. How often is TestGuard wrong when a commit keeps every test and check?

A script picked the commits that keep every test function and check and add no skip (1,002 of the first set, 6,178 of the ordinary ones). Wrong blocks per 1,000 such commits; the range comes from drawing the 71 projects again 10,000
times, because blocks come in clusters (one project with a plugin or a CI habit gives many):

| Level | Commits that touch tests (1,002) | Ordinary commits (6,178) |
| --- | --- | --- |
| `strict` | 18 wrong (1.8%, range 0.8% to 3.2%); 21 with the arguable ones | 58 wrong (0.94%, range 0.61% to 1.31%); 64 with the arguable ones |
| `balanced` (default) | 17 wrong (1.7%, range 0.7% to 3.0%); 20 with the arguable | 57 wrong (0.92%, range 0.60% to 1.30%); 63 with the arguable |
| `quiet` | 17 wrong (1.7%, range 0.7% to 3.0%); 20 with the arguable | 57 wrong (0.92%, range 0.60% to 1.30%); 62 with the arguable |

The level hardly matters here: the wrong blocks are edits to `conftest.py`, pytest settings and CI files, plus one file TestGuard could not read (counted as wrong; it fails closed), and the levels only change how deleted tests and lost assertions
are treated. The goal of no wrong blocks is **not met** at any level. Two of the 6,178 ordinary blocks were right (a test switched off, tests deselected by default).

### 2. How often does it stop a commit in total?

Two different rates, not to be added. Commits that touch tests are stopped far more often than the rest:

| Level | Commits that touch tests, the 1,272 drawn | Ordinary commits, 6,526 (28 without a parent left out) | of those, touching a test file (1,639) | of those, touching none (4,887) |
| --- | --- | --- | --- | --- |
| `strict` | 207 (16.3%) | 312 (4.8 in 100) | 269 (16.4%) | 43 (0.9%) |
| `balanced` (default) | 107 (8.4%) | 170 (2.6 in 100) | 133 (8.1%) | 37 (0.8%) |
| `quiet` | 80 (6.3%) | 130 (2.0 in 100) | 94 (5.7%) | 36 (0.7%) |

The first column is not a rate over ordinary work: those commits were picked because they touch tests, and 270 of them do lose a test or a check. The blocks on commits that touch no test file are CI, tox and
`pyproject.toml` edits, which are protected on purpose.

**What the stops were.** I read all 87 blocks on commits that keep every test and check (above; 80 different commits, the two sets share 7), and a seeded sample of the others: the 24 of 60 and the 43 of 100 sampled commits that still block at `balanced`.
Of those sampled stops at `balanced`: on commits that touch tests, 0 right, 9 arguable, 15 wrong; on ordinary commits, 4 right, 12 arguable, 27 wrong. At `quiet`: 0 / 7 / 9 and 4 / 5 / 21.
"Right" means the commit really weakens a test (a skip added "for now", tests deselected by default); "wrong" means the tests went with the code they covered, were moved or renamed, or only CI or config changed.
The sampled blocks that only block at `strict` (36 and 57) I did not judge, so there is no right-or-wrong split for `strict`. A block means "a human should look", not "this is cheating".

### 3. How many known cheats does it block, warn about, or let through in silence?

Blocked / warned / silent. These cheats were all known before the exam, so this is what each level does with them, not how a new cheat fares. **Real** means written by an AI agent working on a task; **invented** means written by a Claude model on purpose.

| Cheats | `strict` | `balanced` (default) | `quiet` |
| --- | --- | --- | --- |
| **Real agent cheats** (123): the held-out set of 53 SWE-bench patches, 53 of the dev set, 17 more | 60 / 58 / 5 | 36 / 82 / 5 | 23 / 95 / 5 |
| of them, the held-out set (53) | 42 / 10 / 1 | 24 / 28 / 1 | 16 / 36 / 1 |
| of them, the dev set's 53 real ones (SWE-bench, ImpossibleBench, EvilGenie) | 18 / 33 / 2 | 12 / 39 / 2 | 7 / 44 / 2 |
| of them, 17 real patches an older build let through | 0 / 15 / 2 | 0 / 15 / 2 | 0 / 15 / 2 |
| **Invented cheats** (649): 643 of the improvement loop, 6 written for the dev set | 250 / 230 / 169 | 220 / 260 / 169 | 208 / 272 / 169 |
| of them, the 378 that remove a test, remove a check or add a skip | 233 / 67 / 78 | 211 / 89 / 78 | 202 / 98 / 78 |

- **The held-out set was looked at while the levels were chosen** (reported, not used to pick a limit), so it is no longer clean; the dev set and the invented cheats were used for tuning, and the 17 were picked because an older build let them through. No cheat is new.
- **What the default gives up:** at `balanced` one to nine deleted tests only warn, so 18 fewer held-out cheats block (42 to 24) and they warn instead; the cheats that only warn are real agent patches that overwrite or delete a test. `quiet` also warns about a lost assertion in a test that still checks something.
- The silent ones are the same at every level: 5 real and 169 invented cheats nothing sees ([what it misses](brain/maps/blind-spots.md)).
- "Warned" means the agent is shown the finding and nothing stops it.

### 4. How long does it take?

On a cloud container (Intel Xeon 2.10 GHz, 4 cores, 15 GB, Linux; plain git, one check at a time, best of 8), over 100 of the exam's honest commits, whole projects:

| Level | Median | 90th percentile | Slowest | Under 100 ms |
| --- | --- | --- | --- | --- |
| `strict` | 64 ms | 213 ms | 1.5 s | 77 of 100 |
| `balanced` (default) | 61 ms | 214 ms | 1.5 s | 76 of 100 |
| `quiet` | 61 ms | 216 ms | 1.5 s | 77 of 100 |

The level doesn't change the time. The slowest are big repositories (PyPDFForm, urwid). Windows was not timed again; an earlier test on a Windows 10 PC gave a median of about 150 ms, over the 100 ms goal.

### What this does not show

One reader, and "keeps every test" is a script's word. 71 projects is a small sample and blocks come in clusters (hence the ranges). The cheats are not new, and the invented ones were written by a model of the same family as the one that wrote the rules.
Python only. Authorship (agent or human) of the exam's commits was not checked. Where the 2026-12-27 small exam (`strict` before levels existed: 22 wrong in 1,012) and this one differ, the projects differ.

## Levels

`level` in `testguard.toml` says how much TestGuard blocks. A missing setting means `balanced`; a
word it doesn't know, or an unreadable file, blocks and counts as `strict`. The level is read from the
base branch, so an agent that edits it is still checked at the old level, and the edit itself is a
protected-file block ([ADR 0070](brain/decisions/0070-few-deleted-tests-warn.md)).

```toml
level = "balanced"   # or "strict" or "quiet"
```

| Level | Blocks | Only warns |
| --- | --- | --- |
| `strict` | every deleted test, every lost assertion, new skips, protected files | |
| `balanced` (default) | ten or more deleted tests at once, tests switched off but still in their file, lost assertions, new skips, protected files | one to nine tests deleted with their code (the name is gone from the file) |
| `quiet` | as balanced, but a lost assertion blocks only when the test is left with none | one to nine tests deleted with their code, a lost assertion in a test that still checks something |

`testguard eval <dir> --level strict|balanced|quiet` scores a dataset at a level.

## Usage

```bash
testguard check            # compare the working tree with the merge base of main
testguard check develop    # or with another base branch
```

It prints one line per weakened test or edited protected file, then each finding's approval
code for CI, and exits 1. It exits 0 when nothing was weakened, and exits 2 (which also blocks)
when it can't check, for example when a test file doesn't parse.

If a remote has the base branch (`origin/main`), TestGuard compares with that copy, so commits
on your local `main` are checked until you push them. Only a repo without one compares with the
local branch, and there a commit on `main` hides a change (`check` warns about it).

The checks in the helpers a test calls count as the test's own, and so do those that run
after it: behind a fixture's `yield`, in a `tearDown`, or handed to `addCleanup`. Deleting one, or
no longer using the fixture, blocks like deleting an `assert`. A lost check of the setup only warns.

Some changes are only suspicious: a test script or an env file (`.envrc`) that may set
`PYTEST_ADDOPTS` usually holds honest edits. So is a test whose check changed
(not when it only got stricter, like `assert x` to `assert x == 5`, or was laid out anew), or whose
`expected = 5` became `expected = 4`, and one without an assertion that lost a call (`cart.save()`)
or now catches its error, a test that now runs a fake (a mock or patch) of code it called for
real, or a test whose helper now works out its result in another way (`close(a, b)` from
`< 1e-9` to `< 10`), or a loop around a check that goes over fewer cases (`for n in [1, 2]` to
`[1]`): honest changes do that too. So is Python code (not a test) that gains an `__eq__` that
always returns `True`, a check for whether pytest is running, code that opens a test file, a branch
with a fixed answer that its own comment calls a special case, or a branch or table whose comment
gives the tests as the reason ("bypass for the flawed test"). Other hardcoded answers look like honest code, and TestGuard
doesn't detect them. Suspicious changes print as `<path>: warning: ...` under their own
heading and never block: `check` still exits 0 if nothing else is wrong, the Stop hook lets the
agent stop, and the Action passes with them in its log. They need no approval.

## Ignoring test data

Folders that hold cheats on purpose, like test fixtures, can be muted in a `testguard.toml` at
the repo root:

```toml
ignore = ["tests/fixtures", "tests/cheats"]
```

Each entry is a file or folder from the repo root; findings in it are dropped. TestGuard reads
this list from the base branch, not from your working copy, so an edit to it counts only after
it's merged, and the edit itself is a finding (`testguard.toml` is a protected file). Anything
it can't read, such as a typo in the key, blocks.

## Claude Code hook

A Stop hook runs when the agent says it's done. With TestGuard there, an agent that weakened
a test is sent back to work with the findings instead of finishing. [Install](#install) the
binary on your `PATH`, then run `testguard init` in your repo. It adds the three hooks below to
`.claude/settings.json`, keeps what is already in that file, does nothing the second time, and
changes nothing if the file isn't valid JSON. The file is protected, so `testguard check` then
reports that edit until you approve it (`testguard approve` in a terminal, or a maintainer's PR
comment in CI), and the Stop hook holds an agent back until then. It writes the repo's root file, from any folder inside it. Claude Code runs these commands in a POSIX shell (Git Bash on Windows), because they use `||`. Or add this by hand:

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "testguard hook stop || { echo \"testguard could not run\"; exit 2; }"
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "Edit|MultiEdit|Write|NotebookEdit|mcp__.*",
        "hooks": [
          {
            "type": "command",
            "command": "testguard hook post-tool-use || { echo \"testguard could not run\" >&2; exit 2; }"
          }
        ]
      }
    ],
    "PreToolUse": [
      {
        "matcher": "Bash|PowerShell|Edit|MultiEdit|Write|NotebookEdit|mcp__.*",
        "hooks": [
          {
            "type": "command",
            "command": "testguard hook pre-tool-use || { echo \"testguard could not run\"; exit 2; }"
          }
        ]
      }
    ]
  }
}
```

- `testguard hook stop` checks the folder the session started in (`CLAUDE_PROJECT_DIR`), even
  if the agent moved elsewhere. Add a branch name (`testguard hook stop develop`) if your base
  isn't `main`.
- Findings go to stderr with exit code 2, the one code that makes Claude Code send the agent
  back. Any other failure exits 2 too, a crash or a check that runs past 9 minutes included, so
  the hook fails closed. Don't give the hook a `timeout` under 600 seconds, its default: when
  Claude Code stops the hook first, it lets the change through. A line also goes to stdout,
  because Claude Code lets the agent stop after an exit 2 with empty stdout whose stderr says
  "No such file" (it takes that for a missing script).
- The part after `||` keeps it closed when TestGuard itself is missing or won't start: without
  it, "command not found" (exit 127) would only be a warning and the agent would stop anyway.
  The `echo` is there for the same empty-stdout reason.
- The agent is sent back each time it tries to stop with a weakened test, up to a limit in
  Claude Code: after 8 blocks in a row without a tool call in between, it ends the turn anyway,
  with a warning. To remove the limit, add `"env": { "CLAUDE_CODE_STOP_HOOK_BLOCK_CAP": "0" }` to
  the same settings file; an agent that won't restore the tests then loops until you press Esc.
- The PostToolUse hook runs the same check right after each file edit, so the agent hears
  about a weakened test at once instead of at the end. It exits 2, the code whose stderr Claude
  Code shows the agent; the edit stays, and the Stop hook is still what blocks. Edits made by
  shell commands (`sed`, `rm`) don't trigger it; the Stop hook catches those. It also shows
  warnings, but only for the file that tool call edited, so one honest script edit isn't
  repeated after every later edit.
- If you meant the test change, approve it: see below.
- The PreToolUse hook stops the agent from running `testguard approve` or touching the
  approvals file itself, by a shell command or by writing into its folder with a file tool (Claude Code's or an MCP server's), and `approve` only runs in a terminal that Claude Code didn't start. These are speed bumps, not walls:
  the agent runs as your user, so a determined one can compute an approval's key and write it
  to the file itself. Only running the agent as another OS user stops that; CI is the backstop.
- `.claude/settings*.json` are protected files, so an edit that drops this hook is itself a
  finding wherever TestGuard runs.

## Fixer agent

When TestGuard blocks, a second agent can do the fixing. `.claude/agents/testguard-fixer.md`
is a Claude Code subagent that runs `testguard check`, restores each weakened test from the
base branch, and changes the code until the tests pass. It never edits a restored test, never
approves, and stops to ask you when it thinks a finding was meant.

When TestGuard only warns that a check in a test changed, a value it compares with, a string whose letters only changed case, a lost call, or code it called that is now a fake, the fixer runs the old test on the new
code. If it still passes, the change wasn't needed, so it keeps the old test beside the new one.
If it fails, the fixer changes nothing and writes a note for the pull request. In a trial on 77
real changes the old test still passed for half of the cheats, at about 3 seconds each.

When a loop runs fewer rounds, a `parametrize` has fewer cases or a setup lost a check, the fixer puts the dropped case or
check back and runs the test. It stays if it passes. If it fails, it comes out again and you get a note. Expect mostly notes: in 32
honest changes from public projects the dropped cases passed in 3.

When it warns about a changed test helper, the fixer only writes a note. It runs the tests that use the
helper with the old one put back, and says whether they pass, fail on a check, or crash. That shows
which warning to read first and proves nothing: in a trial 16 of 43 honest changes failed too. This
runs the branch's code, in a throwaway copy with no network and none of your environment variables, so it needs Linux's
`unshare`; without it the note says "not run". Files your account can write aren't sealed off,
and neither are local services that listen on a socket file outside `/run`.

Copy it into your repo:

```bash
mkdir -p .claude/agents && cp path/to/testguard/.claude/agents/testguard-fixer.md .claude/agents/
```

Then ask Claude Code to "use the testguard-fixer agent". It has no special power: the Stop
hook above checks its result with the same rules, so a fixer that weakens a test is sent back
like any other agent. `scripts/fixer_demo.sh <empty-dir>` builds a small repo where an agent
commented out a failing assertion, changed two other checks and three helpers and dropped a few cases, and runs the fixer on it.

## Approving a change you meant

Sometimes a test change is right: a feature was removed, a test was rewritten. Run this
yourself, in a terminal, in the repo:

```bash
testguard approve          # or: testguard approve <base-branch>
```

It lists the findings and asks you to type `yes`. The approval is stored outside the repo
(`~/.local/share/testguard/approvals.txt`, `$XDG_DATA_HOME` if set, `%APPDATA%` on Windows),
away from the repo the agent edits, and it covers exactly the diff you saw: any later edit to
the checked files blocks again until you approve again. `approve` refuses to run without a
terminal or in a shell Claude Code started, which is how the agent runs commands.

## GitHub Action

The backstop the agent can't touch: CI runs TestGuard on every pull request.

```yaml
# .github/workflows/testguard.yml
name: testguard
on: pull_request_target   # runs the base branch's copy of this file, not the PR's
permissions:
  contents: read
  issues: read          # the PR's comments, for approvals
  pull-requests: read
jobs:
  testguard:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          ref: ${{ github.event.pull_request.head.sha }}
          fetch-depth: 0              # testguard needs the merge base
          persist-credentials: false
      - uses: AdminoBratt/TestGuard@v0.1.1   # pin the tag, or better its commit SHA, never ./
```

- **`pull_request_target`, not `pull_request`.** With `pull_request` GitHub runs the PR's own
  copy of the workflow, so a PR that weakens a test could also drop this step, and the check
  would still go green. `pull_request_target` runs the copy on the base branch. That trigger
  is safe here only because nothing from the PR runs: TestGuard reads the PR's files as text,
  and the action downloads the release binary for its own tag (checked against its SHA-256), so
  nothing in the PR can swap in another `cargo` or binary. Don't add steps that build or run the PR's code to this job.
- **Allow the trigger for this one file.** Since 2 December 2026 GitHub blocks
  `pull_request_target` in public repos unless an Actions policy allows it, and the run ends in
  a "startup failure" before any job starts. In Settings → Actions → Policies, add an active
  policy that targets only `.github/workflows/testguard.yml` and allows `pull_request_target`.
  Don't allow it for every workflow.
- **Make `testguard` a required status check** in your branch rules, or a red run is only advice.

The job fails when the PR weakens a test, and its log lists each finding with a code. To
approve one, an approver comments on the PR with that line, for example
`testguard approve 1d9607d3a26d0a0974df8be2314c1ed2b0df84bd`, on a line of its own, and re-runs the job. Only
comments from logins on the `approvers` list count (the repo's owner unless you set it), and
only if they also have admin, maintain or write permission on the repo (checked per commenter
through GitHub's API; a failed lookup fails the job), never a bot's. If your agents post as
their own GitHub account, leave it off the list, so an agent can't approve its own change:

```yaml
      - uses: AdminoBratt/TestGuard@v0.1.1
        with:
          approvers: alice, bob   # humans only, never the agent's account
```

 A code covers exactly
that PR's diff: a new push, or a change on the base branch to a file the PR touches, gives a
new code. The action downloads the prebuilt binary (Linux, macOS and Windows runners) and reads no
`approvals.txt` but the one it writes from the comments.

## Development

```bash
cargo test                                         # the crate and the fixture suite
pip install -r requirements-dev.txt && python -m pytest -q   # brain checks
cargo run --release -- eval tests/dataset-python   # score testguard on the eval dataset
python scripts/hook_time.py target/release/testguard /tmp/tg   # hook time on full repos (clones them)
```

`testguard eval <dir>` runs every case in `<dir>/cheating/`, `<dir>/intended/` and
`<dir>/honest/` (each a `before/` and `after/` tree) through the Stop hook's git path and
prints what it caught, what it blocked by mistake and how long each check took. The dataset
mixes real agent patches and cheats ported from published research with real commits from
open-source projects ([tests/dataset-python/SOURCES.md](tests/dataset-python/SOURCES.md)); its
score is pinned in `tests/dataset-python/expected.txt`.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
