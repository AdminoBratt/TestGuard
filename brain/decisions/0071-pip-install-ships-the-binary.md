---
title: "ADR 0071: pip install ships the binary, crates.io is dropped"
type: decision
tags: [note, software-engineering, rust]
aliases: [pip package, PyPI, maturin]
created: 2026-12-29
updated: 2026-12-29
source: "[[2026-12-29-pip-package]]"
status: seed
---

# ADR 0071: pip install ships the binary, crates.io is dropped

## In short

`pip install testguard` installs the finished `testguard` program, no Rust needed. It is built
with maturin from the existing `Cargo.toml`. crates.io is dropped for good.

## Context

testguard checks Python projects, and their owners mostly have Python and pip but not Rust.
crates.io needs Rust to install, the name `testguard` is taken there, and the crate was over its
10 MB limit ([[2026-12-21-v0-1-gap-review]]). Admino dropped it on 2026-12-29.

## Decision

- Root `pyproject.toml` gets a `[build-system]` for maturin with `bindings = "bin"`: the wheel is
  the compiled executable placed on the user's `PATH`, with no Python code. Think of a wheel as
  a zip that pip unpacks into place; here the zip holds one program.
- The wheel is about 4.5 MB (the `exclude` list keeps `tests/`, `brain/`, `scripts/` and `docs/`
  out). The version comes from `Cargo.toml`, so there is one place to bump.
- The wheel is platform-specific: Linux, macOS (two chips) and Windows each need their own, built
  by the release workflow. A plain `maturin build` on a new Linux gives a `manylinux_2_39` tag
  that old systems refuse; the release build must ask for `--compatibility manylinux2014`
  (maturin uses zig for that) or build in maturin's container.
- Rust choice: no new crate or code, only packaging metadata. `bindings = "bin"` over `pyo3`,
  because testguard is a program, not a library Python calls.

## Publishing (built 2026-12-31, for v0.1.1)

- `release.yml` builds a wheel on each of the four targets (Linux with `--zig --compatibility
  manylinux2014`, tried locally: 4 MB, installs and runs in a clean venv) and a `pypi` job uploads
  them with trusted publishing (no stored token; PyPI trusts owner, repository, `release.yml` and
  environment `pypi`). It runs only on a `v*` tag and only after the GitHub release job
  succeeded, because a PyPI version number can never be reused. A tag that differs from the
  version in `Cargo.toml` fails the build. Decided 2026-12-29: v0.1.0 ships on GitHub first, pip
  follows as v0.1.1.
- pip has no "pre-release" flag for `0.1.1`: only versions like `0.1.1rc1` are hidden by default,
  so `pip install testguard` finds it. The pre-release label lives on the GitHub release only.
- No sdist: a system without a wheel gets pip's "no matching distribution", not a Rust build.

## Not done yet
- The name `testguard` on PyPI looked free on 2026-12-29, but PyPI can refuse a free-looking
  name; only the first upload shows.
