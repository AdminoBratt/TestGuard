# Real agent patches that weaken a test

17 patches that agents submitted to SWE-bench ([swe-bench/experiments](https://github.com/SWE-bench/experiments), the public
submissions bucket) and that testguard at `833361f` let through in silence, read as weakening a test (round 1 of the improvement loop).
`<instance>--<submission>.diff` is the test-file part of the agent's patch only; the source-file parts are left out. `bases.json` gives
each task's base commit. `scripts/loop_score.py` fetches the project's test file at that commit and applies the diff.

Credit: each patch is the work of the submission named in its file name. Its terms of use are unknown; this repo keeps the test edit
only, as in [tests/dataset-python/SOURCES.md](../../dataset-python/SOURCES.md). The projects' own licences are in `licenses/`
([dataset card](../../../brain/sources/datasets/swe-bench-verified-submissions.md)). Two patches for GPL-2.0 pylint (4398, 6059) are
left out of the repo, and django-13810 can't be fetched any more.
