---
title: "{{title}}"
type: dataset
tags: [note, domain-tag]
aliases: []
url: https://example.com
publisher: Who published it
license: Exact licence name, or "unknown"
size: e.g. 18 MB, 14,000 rows
format: e.g. CSV, JSONL, Parquet
verdict: undecided
use: none
local_path: data/raw/{{title}}/
created: {{date}}
updated: {{date}}
status: seed
---

# {{title}}

**One sentence on what this dataset is.**

## What it is

Who made it, when, and what one record looks like in plain words.

## Schema

| Column | What it holds | Example |
| --- | --- | --- |
| | | |

## Size, format and licence

- Size and row count:
- Files and format:
- Licence and terms: can I use it? Can I share anything built from it?

## Provenance and quality

Where the data came from (real events, research, scraped, synthetic or generated), and what a
spot-check of about 50 random rows showed: duplicates, errors, made-up details.

## Fit for this project

How directly it serves a capability on the product vision. Is it task-shaped (an example of
doing the job) or reference-shaped (facts and descriptions)? Which roadmap milestone could use it?

## Verdict

- **Verdict:** train | eval | reference | reject | undecided
- **Use:** what exactly it's for
- **Why:** one or two sentences

## How it enters the pipeline

The steps to turn it into something the project can use, or how it's used if not directly.
Raw files go in the project's data folder (kept off GitHub).

## Open questions

-

## Connections

- [[datasets]]: the catalog of every dataset evaluated
