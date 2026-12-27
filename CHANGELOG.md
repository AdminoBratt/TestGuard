# Changelog

## v0.1.0

First public release, for Go and Python.

- `testguard check` finds deleted tests, dropped assertions, new skips and edits to protected
  files; for Python also pytest config that hides tests. Test scripts and env files that may
  mute tests are warnings, never blocks.
- In Python, a check that never runs or whose failure is swallowed counts as removed.
- Edits to GitHub workflows, Makefiles, `.travis.yml`, tox, pytest and coverage config are judged by
  setting (for `noxfile.py`, only versions, package names and comments; for a Makefile, only comments and recipes): harmless ones pass, unclear ones warn, and
  those that plainly switch tests off block.
- Claude Code Stop, PostToolUse and PreToolUse hooks; `testguard approve` for a human to approve
  a finding; a fixer subagent.
- A GitHub Action that downloads the release binary, checks its SHA-256, and takes approvals
  from `testguard approve <code>` PR comments by listed approvers only.
- Prebuilt binaries for Linux x86-64, macOS (Intel and Apple silicon) and Windows x86-64.
- Not on crates.io yet; install with `cargo install --locked --git`.
