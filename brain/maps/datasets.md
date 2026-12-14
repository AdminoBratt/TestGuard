---
title: Datasets
type: map
tags: [note, agent-safety]
aliases: [dataset catalog, training data, eval data]
created: 2026-12-14
updated: 2026-12-14
status: seed
---

# Datasets

The catalog of every dataset looked at for this project, each with a **dataset card** in
`sources/datasets/`. When a new dataset is shared, Claude evaluates it, writes its card from
`templates/dataset.md`, and adds a row here (rule in `CLAUDE.md`). This is the shopping list
for the work on [[roadmap]].

## How a dataset is judged

1. **Is it task-shaped?** Examples of *doing the job* teach more than facts and descriptions.
2. **Does it serve a capability on the [[product-vision]]?** Judge it against the end product.
3. **Can I trust it?** Known origin, spot-checked rows, no made-up details.
4. **Can I use it?** The licence allows the use, and sharing anything built from it.
5. **Train or test, never both.** A dataset used to score must never be trained on.

Verdicts:

| Verdict | Meaning |
| --- | --- |
| `train` | Goes into the training set |
| `eval` | Held back for scoring only, never trained on |
| `reference` | Useful knowledge, not training |
| `reject` | Not worth the time; the card says why |
| `undecided` | Needs a spot-check or more information first |

## The catalog

None yet. Each row links to a card in `sources/datasets/`.

| Dataset | What it is | Licence | Verdict | Use |
| --- | --- | --- | --- | --- |

## Where the raw data goes

Raw files live in the project's data folder, which is gitignored, so data never goes to
GitHub; only the cards do.
