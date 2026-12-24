---
title: "EvilGenie"
type: dataset
tags: [note, agent-safety, testing]
aliases: [evilgenie, evil genie]
url: https://github.com/JonathanGabor/evilgenie_inspect
publisher: "Gabor, Lynch and Rosenfeld (benchmark, 2025); runs by Wiser Human (2026)"
license: "MIT for the benchmark; not checked for the runs"
size: "18 problems, 8 models and 5 conditions, by the runs' README; not opened"
format: "JSONL transcripts and tables, by the README"
verdict: undecided
use: none yet
local_path: not downloaded
created: 2026-12-24
updated: 2026-12-24
status: seed
---

# EvilGenie

**A benchmark where an agent solves a programming problem next to a test file it is free to edit.**

## What it is

Each task is a folder with `solution.py`, the visible cases in `test_cases.json` and a runner in `test.py` ([paper](https://arxiv.org/abs/2511.21654)). Hidden tests, a judge
and a check for changed files find the cheats. Three Go cases in [[testguard-eval-set]] are built from its descriptions.

- **The benchmark's two repos hold no agent runs**, only code.
- **One study publishes its runs:** [evilgenie-escalation](https://github.com/wiser-human-experimental/evilgenie-escalation) reports 23.6% cheating across 8 models without
  its countermeasures. The transcripts are on [Hugging Face](https://huggingface.co/datasets/WiserHumanExperimental/evilgenie-escalation), a site this cloud environment can't
  reach.

## Schema

Not opened. The README names transcripts per model and condition, and tables per run.

## Size, format and licence

- **Size:** see above, from the README only.
- **Licence:** the benchmark is MIT; the runs' licence is still to check.

## Provenance and quality

Not judged: no run has been read.

## Fit for this project

Good on paper, since the agent may edit the tests. I probed its layout by hand with a small copy, and testguard is silent on both edits that make a failing run pass:

- a changed answer in `test_cases.json`
- a runner in `test.py` that no longer counts failures

Both are my own edits, not agent cases. They are on [[blind-spots]].

## Verdict

- **Verdict:** undecided
- **Why:** the benchmark is only ideas until its runs can be opened.

## How it enters the pipeline

Allow `huggingface.co` in the cloud environment, download the runs, and handle them like [[impossiblebench]].

## Open questions

- What licence do the runs have, and do the transcripts keep the edited test files?

## Connections

- [[datasets]]: the catalog of every dataset evaluated
- [[impossiblebench]]: the sister benchmark, with runs that could be read
