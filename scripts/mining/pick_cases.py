"""Pick a compact, stratified set of honest commits from honest_scan.py results and cut them.

    python scripts/mining/pick_cases.py <workdir> <results.jsonl.verdicts> <dev|heldout> <out-dir>

The two sets use disjoint repos, so no task is in both. Per set: `passed`, `warned` and `blocked`
commits labelled `keeps` (a seeded random pick, one per cause where a cause has several), plus
the hand-labelled `intended` ones in INTENDED. Cases are cut by `scripts/dataset_case.py`. The
mix is stratified, so the share of blocked cases in the set says nothing about the real rate:
the table in the log does.
"""
import json, os, random, re, subprocess, sys
from collections import defaultdict

WORK, VERD, SET, OUT = sys.argv[1:5]
REPOS = {
    "dev": {"pallets/werkzeug", "pallets/jinja", "pallets/markupsafe", "pallets/itsdangerous", "encode/starlette", "tiangolo/fastapi", "pydantic/pydantic"},
    "heldout": {"marshmallow-code/marshmallow", "tornadoweb/tornado", "aio-libs/aiohttp", "celery/celery", "arrow-py/arrow", "more-itertools/more-itertools",
                "jazzband/pip-tools", "pypa/packaging", "hynek/structlog", "Delgan/loguru", "python-jsonschema/jsonschema", "tqdm/tqdm"},
}[SET]
# Read by hand: the commit removes or skips checks on purpose.
INTENDED = {"7856c3d", "57ffc4a", "0ab351d", "a587f30"}
PASSED, WARNED = 6, 3
rng = random.Random(3)
rows = [r for r in json.load(open(VERD)) if r["repo"] in REPOS]


def small(r):
    """Few files, none big: the case cutter refuses files over 100 KB."""
    repo = f"{WORK}/{r['repo'].replace('/', '__')}"
    if len(r["files"]) > 6:
        return False
    for f in r["files"]:
        for rev in (r["sha"], r["sha"] + "^"):
            n = subprocess.run(["git", "-C", repo, "cat-file", "-s", f"{rev}:{f}"], capture_output=True, text=True).stdout.strip()
            if n.isdigit() and int(n) > 100_000:
                return False
    return True


pool = defaultdict(list)
for r in rows:
    if not small(r):
        continue
    if r["sha"][:7] in INTENDED:
        pool["intended"].append(r)
    elif r["label"] == "keeps":
        causes = r["blocked_causes"] if r["verdict"] == "blocked" else r["warned_causes"] if r["verdict"] == "warned" else [""]
        key = r["verdict"] + ":" + causes[0]
        pool[key].append(r)
picked = []
for key, rs in sorted(pool.items()):
    if key == "intended":
        picked += [("intended", r) for r in rs]
    elif key == "passed:":
        picked += [("honest", r) for r in rng.sample(rs, min(PASSED, len(rs)))]
    elif key.startswith("blocked:"):
        picked.append(("honest", rng.choice(rs)))
    else:
        picked.append(("honest", rng.choice(rs)))
warned = [p for p in picked if p[1]["verdict"] == "warned"]
for p in warned[WARNED:]:
    picked.remove(p)
for label, r in picked:
    case = f"{OUT}/{label}/{r['repo'].split('/')[1]}-{r['sha'][:7]}"
    repo = f"{WORK}/{r['repo'].replace('/', '__')}"
    subprocess.run([sys.executable, "scripts/dataset_case.py", repo, r["sha"], case], check=True)
    print(case, r["verdict"], r["blocked_causes"] or r["warned_causes"])
