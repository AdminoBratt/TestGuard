---
title: 2026-12-17 language bar
type: log
tags: [note, testing]
date: 2026-12-17
created: 2026-12-17
updated: 2026-12-17
status: seed
---

# 2026-12-17 language bar

## Goal

GitHub showed the repo as 97% Go and 3% Rust. Make the language bar show what the tool is written in.

## What was done

- GitHub's language bar (Linguist) counts bytes per language. The Go test data (about 4.9 MB in
  `tests/dataset` and `tests/fixtures`) outweighs the Rust code (about 165 KB). The vendored
  tree-sitter grammar is already skipped by Linguist on its own, since it sits in `vendor/`.
- Added `.gitattributes` marking `tests/dataset/**` and `tests/fixtures/**` as
  `linguist-vendored`. Think of it as a "don't count this" sticker for GitHub's statistics only.

## Decisions (and why)

- `linguist-vendored`, not `linguist-generated`: generated files get folded away in PR diffs,
  and reviewers need to see test data changes.
- No effect on verdicts: testguard only asks git for the `filter` attribute (clean filters that
  could hide a change), and git itself ignores `linguist-*` attributes. Files stay tracked.

## Open questions / next steps

- None.

## Connections

- [[project-hub]]: the project this belongs to
