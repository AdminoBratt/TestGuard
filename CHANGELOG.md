# Changelog

## Unreleased

- Fewer wrong blocks: a fixture changed after its skip, a plugin project's own hooks named in `setup.py`, names that only look
  like pytest hooks, and pictures in a folder named `pytest/`.
- Fewer wrong blocks on CI files: a CI config deleted while another workflow runs the same tests, and a trigger removed from a
  workflow that runs none. A program's own `exit(1)` no longer counts as a skipped test.
- A test command inside `bash -c "..."` that is removed or weakened now blocks.
- Fewer false alarms: fixtures that are only added to a `conftest.py`, a reformatted `conftest.py`, example env files and scripts
  that have nothing to do with tests, unittest checks rewritten as plain asserts, and files git lists as changed when their bytes
  are the same.
- The GitHub Action accepts an approve comment with up to three spaces in front.

## v0.1.1

- `pip install testguard` installs the program from PyPI, no Rust needed ([[0071-pip-install-ships-the-binary]]).
- `testguard init` adds the three Claude Code hooks to `.claude/settings.json`; `testguard --version` prints the version.

## v0.1.0

First public release, for Python.

- `testguard check` finds deleted tests, dropped assertions, new skips and edits to protected
  files, and pytest config that hides tests. Test scripts and env files that may
  mute tests are warnings, never blocks.
- A project without Python tests gets a message that none of its tests were checked.
- A check that never runs or whose failure is swallowed counts as removed.
- Edits to GitHub workflows, Makefiles, `.travis.yml`, tox, pytest and coverage config are judged by
  setting (for `noxfile.py`, only versions, package names and comments; for a Makefile, only comments and recipes): harmless ones pass, unclear ones warn, and
  those that plainly switch tests off block.
- Claude Code Stop, PostToolUse and PreToolUse hooks; `testguard approve` for a human to approve
  a finding; a fixer subagent.
- A GitHub Action that downloads the release binary, checks its SHA-256, and takes approvals
  from `testguard approve <code>` PR comments by listed approvers only.
- Prebuilt binaries for Linux x86-64, macOS (Intel and Apple silicon) and Windows x86-64.
- Not on crates.io (dropped for good, [[0071-pip-install-ships-the-binary]]); install from the release archives or `cargo install --locked --git` (`pip install testguard` comes with v0.1.1).
