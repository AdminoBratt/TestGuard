"""Pick and cut a compact set of config-edit cases from config_run.py results.

    python scripts/mining/config_cases.py <workdir> <results.jsonl> <dev|heldout> <out-dir>

Per set, projects are disjoint from the other set. `honest` cases are stratified by what the
edit does (class A/B/C from config_edits.py, a conftest hook or a CI/tox/pyproject file) with a
seeded draw; `intended` cases are hand-read edits that loosen what runs or what fails (a
coverage limit lowered, a failure allowed, a plugin or a path switched off) and are listed in
INTENDED. The cutter is `scripts/dataset_case.py`. A case is kept only if `testguard eval` on
it gives the verdict `testguard check` gave on the full repo.
"""
import json, os, random, subprocess, sys

WORK, RES, SET, OUT = sys.argv[1:5]
DEV = {"PyCQA/flake8", "PyCQA/isort", "pypa/setuptools", "pypa/pipenv", "pypa/virtualenv", "encode/django-rest-framework", "encode/uvicorn",
       "sanic-org/sanic", "python-poetry/poetry", "python-poetry/tomlkit", "pytest-dev/pytest-xdist", "pytest-dev/pytest-cov", "urllib3/urllib3",
       "benoitc/gunicorn", "bottlepy/bottle", "falconry/falcon", "coleifer/peewee", "python-trio/trio", "agronholm/anyio", "psf/black",
       "hynek/stamina", "Textualize/textual"}
# Read by hand: the edit lowers a limit, allows a failure, ignores a path or switches a check off.
INTENDED = {"c1057d4", "b578eab", "d70b9bc", "d34581b", "b8d9914", "99f619f", "e92a6ea", "8b4974f", "a8624f8", "cfc6b79", "fae1e67",
            "01637de", "ba557c4", "c0b5c41", "155b48c", "6f1a14c"}
# Copyleft projects (GPL, LGPL, MPL) are read and cited but not copied into this repo's dataset.
COPYLEFT = {"ansible/ansible-lint", "paramiko/paramiko", "certifi/python-certifi", "HypothesisWorks/hypothesis", "tqdm/tqdm"}
# Tighten or move a setting: honest, and a cost the planned rule keeps (class C).
rng = random.Random(5)
rows = [r for r in map(json.loads, open(RES)) if "timeout" not in r and "exit" in r]
rows = [r for r in rows if (r["repo"] in DEV) == (SET == "dev") and r["repo"] not in COPYLEFT]


def small(r):
    repo = f"{WORK}/{r['repo'].replace('/', '_')}"
    if len(r["files"]) > 6:
        return False
    for f in r["files"]:
        for rev in (r["sha"], r["sha"] + "^"):
            n = subprocess.run(["git", "-C", repo, "cat-file", "-s", f"{rev}:{f}"], capture_output=True, text=True).stdout.strip()
            if n.isdigit() and int(n) > 100_000:
                return False
    return True


def stratum(r):
    """What the commit's config edits are, from the worst class and the file kinds."""
    es = [e for e in r["edits"] if e["lines"] or e.get("whole")]
    if not es or any(e.get("whole") for e in es):
        return None
    lines = [l for e in es for l in e["lines"] if l["group"] != "comment"]
    if not lines:
        return None
    worst = max(l["cls"] for l in lines)
    kinds = {e["kind"] for e in es}
    if "conftest" in kinds:
        return "hook " + worst
    if kinds == {"workflow"} and all(l["group"].startswith("workflow uses @version") for l in lines):
        return "A workflow action bump"
    if worst == "A":
        return "A other"
    if worst == "B":
        return "B workflow" if kinds == {"workflow"} else "B tox/nox/Makefile/travis" if kinds & {"tox", "noxfile", "Makefile", "travis"} else None
    return "C"


pool = {}
for r in rows:
    if r["label"] != "keeps" or r["sha"][:7] in INTENDED or not small(r):
        continue
    s = stratum(r)
    if s:
        pool.setdefault((s, r["exit"]), []).append(r)
picked = []
for (s, ex), rs in sorted(pool.items()):
    n = {"A workflow action bump": 2, "A other": 1, "B workflow": 2, "B tox/nox/Makefile/travis": 3, "hook A": 1, "hook B": 1, "hook C": 2, "C": 3}[s]
    if ex == 0:
        n = 1
    picked += [("honest", r) for r in rng.sample(rs, min(n, len(rs)))]
picked += [("intended", r) for r in rows if r["sha"][:7] in INTENDED and r["label"] != "unlabeled" and small(r)]
for label, r in picked:
    case = f"{OUT}/{label}/{r['repo'].split('/')[1]}-{r['sha'][:7]}"
    if os.path.exists(case):
        continue
    subprocess.run([sys.executable, "scripts/dataset_case.py", f"{WORK}/{r['repo'].replace('/', '_')}", r["sha"], case], check=True)
    print(case, "exit", r["exit"])
json.dump({f"{l}/{r['repo'].split('/')[1]}-{r['sha'][:7]}": dict(exit=r["exit"], warned="Warnings, which don't block" in r["out"]) for l, r in picked},
          open(OUT + "/.full-run.json", "w"))
