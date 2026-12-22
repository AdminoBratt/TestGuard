"""Turn config_run.py results into the table for the config-edit rule.

    python scripts/mining/config_table.py <results.jsonl> [--weak]

Prints, per file kind and key group: class (A can't affect the tests, B might, C does), how many
edits (commit x file) and commits touch it, how many honest blocks it appears in, and how many
blocks it would save alone. Then the share of honest blocks saved if class A passed and class B
warned. `--weak` lists the lines that look like weakening, for reading by hand.
"""
import json, re, sys
from collections import Counter, defaultdict

BUCKETS = [  # (kind regex, group regex, class) -> the row name in the compact table
    ("workflow|travis", r"uses @version", "CI `uses: x@version` bumped, same action"),
    ("workflow|travis", r"metadata|trigger|comment", "CI comments, `name`, `permissions`, `on:` events, cache, artifacts"),
    ("workflow|travis", r"ci run", None),
    ("workflow|travis", r"continue-on-error|exclude|fail-ci-if-error|allow_failures|ignore", "CI `continue-on-error`, matrix `exclude`, `allow_failures`, `fail_ci_if_error`"),
    ("workflow|travis", r".", "CI Python/OS matrix, `env`, `if`, `needs`, other keys, other actions"),
    ("tox", r"lint/docs|comment|description|requires|allowlist|isolated|skip", "tox lint/docs envs, comments, descriptions, tox-level settings"),
    ("tox", r"envlist|deps|setenv|set_env|passenv|basepython|section|other|depends|dependency", "tox `envlist`, `deps`, `setenv`, `basepython`, new or removed env sections"),
    ("tox", r"commands|ignore", None),
    ("Makefile|noxfile", r"syntax|comment", "Makefile/noxfile comments, imports, syntax"),
    ("Makefile|noxfile", r"command", None),
    ("Makefile|noxfile", r".", "Makefile/noxfile Python setup"),
    ("pyproject|setup.cfg", r"comment|metadata|lint/|output|minversion|junit|log_|isolated", "project metadata, lint, format and type-check tables, comments"),
    ("pyproject|setup.cfg", r"dependenc|requires|build-system|install_requires|python_requires|extras|other", "dependencies, `requires-python`, `build-system`"),
    ("pyproject|setup.cfg|pytest.ini|coveragerc", r"pytest (addopts|testpaths|filterwarnings|python_|xfail|norecursedirs|ignore|usefixtures|required)|pytest11", "pytest `addopts`, `testpaths`, `filterwarnings`, `python_files`, `xfail_strict`, `norecursedirs`, a pytest plugin entry"),
    ("pyproject|setup.cfg|pytest.ini|coveragerc", r"fail_under", "coverage `fail_under`"),
    ("pyproject|setup.cfg|pytest.ini|coveragerc", r"coverage|pytest", "coverage `omit`/`source`/`exclude`, pytest `markers`, asyncio and other pytest keys"),
    ("pyproject|setup.cfg", r"task|embedded|tool", None),
    ("conftest", r"markers only|report_header|unconfigure|addoption$|other keys", "conftest hook that can't change what runs (`pytest_report_header`, markers-only `pytest_configure`, `pytest_addoption`)"),
    ("conftest", r"pytest_configure|addoption \(default", "conftest `pytest_configure` or `pytest_addoption` with a default"),
    ("conftest", r".", "conftest collection and run hooks, `collect_ignore`, `pytest_plugins`"),
]


CMD = {"A": "lint, docs, build or publish commands", "B": "install and setup commands", "C": "commands that run the tests (`pytest`, `tox`, `nox`, `coverage`)"}


def bucket(kind, group, cls):
    """(row name, class) of a (file kind, key group, class)."""
    where = "CI `run:`" if kind in ("workflow", "travis") else kind
    for kr, gr, name in BUCKETS:
        if re.fullmatch(kr, kind) and re.search(gr, group):
            return (name or f"{where} {CMD[cls]}"), cls
    return f"{kind} other", cls


RANK = {"A": 0, "B": 1, "C": 2, "W": 3}  # W: a whole file added or deleted, not read line by line
CONFIG_BLOCK = re.compile(r"protected file was|the test settings .* changed|pytest hooks, collection settings")
rows = [json.loads(l) for l in open(sys.argv[1])]


def blocks(out):
    """[(path, message)] of the blocking findings (before the warnings header)."""
    head = out.partition("Warnings, which don't block")[0]
    return [(m.group(1), m.group(2)) for l in head.splitlines() if (m := re.match(r"^([\w./@+\-]+): (.*)", l)) and "testguard approve" not in l]


def file_class(e):
    if e.get("whole"):
        return "W"
    cs = [l["cls"] for l in e["lines"] if l["group"] != "comment"] or ["A"]
    return max(cs, key=RANK.get)


stat = defaultdict(lambda: dict(edits=set(), commits=set(), blocked=set(), alone=set()))
pop = Counter()
honest_blocked = []
for r in rows:
    if "timeout" in r:
        pop["timeout"] += 1
        continue
    pop["commits"] += 1
    pop[("exit", r["exit"], r["label"])] += 1
    by_path = {e["path"]: e for e in r["edits"]}
    blk = blocks(r.get("out", "")) if r["exit"] == 1 else []
    cfg_blk = [p for p, m in blk if CONFIG_BLOCK.search(m)]
    only_config = bool(blk) and len(cfg_blk) == len(blk)
    blocking_groups = set()
    for p in cfg_blk:
        e = by_path.get(p)
        if e is None:
            continue
        for l in e["lines"]:
            if l["group"] != "comment":
                blocking_groups.add((e["kind"], l["group"], l["cls"]))
    for e in r["edits"]:
        for g in {(e["kind"], l["group"], l["cls"]) for l in e["lines"]}:
            stat[g]["edits"].add((r["repo"], r["sha"], e["path"]))
            stat[g]["commits"].add((r["repo"], r["sha"]))
    if r["exit"] == 1 and r["label"] == "keeps":
        honest_blocked.append(r)
        for g in blocking_groups:
            stat[g]["blocked"].add((r["repo"], r["sha"]))
            if only_config and len(blocking_groups) == 1:
                stat[g]["alone"].add((r["repo"], r["sha"]))

if "--weak" in sys.argv:
    WEAK = re.compile(r"continue-on-error:\s*true|allow_failures|allow-failures|--deselect|-k\s+[\"']?not|--ignore|\bskip|xfail|"
                      r"fail[_-]under|filterwarnings|ignore_outcome|ignore_errors|\bexclude|norecursedirs|testpaths|addopts|"
                      r"--no-cov|-p no:|\|\|\s*true|collect_ignore|paths-ignore|fast_finish", re.I)
    for r in rows:
        for e in r["edits"]:
            ls = [l for l in e["lines"] if l["cls"] == "C" and WEAK.search(l["text"])]
            if ls:
                print(f"## {r['repo']}@{r['sha'][:7]} {e['path']}  {r['subject'][:70]}")
                for l in ls[:8]:
                    print(f"   {l['sign']} {l['text'][:130]}")
    sys.exit()

n_edits = sum(len(r["edits"]) for r in rows)
print(f"commits {pop['commits']} (timeouts {pop['timeout']}), edits {n_edits}")
for k, v in sorted((k, v) for k, v in pop.items() if isinstance(k, tuple)):
    print("  exit", k[1], k[2], v)
print(f"\nhonest (keeps) commits blocked: {len(honest_blocked)}")

# groups seen under 3 times fold into one "other" row per file and class
folded = defaultdict(lambda: dict(edits=set(), commits=set(), blocked=set(), alone=set()))
for g, s_ in stat.items():
    key = g if len(s_["edits"]) >= 3 else (g[0], "(other keys)", g[2])
    for f in s_:
        folded[key][f] |= s_[f]
if "--compact" in sys.argv:
    comp = defaultdict(lambda: dict(edits=set(), commits=set(), blocked=set(), alone=set()))
    for g, s_ in stat.items():
        b = bucket(*g)
        for f in s_:
            comp[b][f] |= s_[f]
    # a commit is saved by a row alone when every non-comment line in its blocking files is in that row
    print("| Row | Class | Edits | Commits | Honest blocks it is in | Share of honest blocks | Blocks only it causes |\n| --- | --- | --- | --- | --- | --- | --- |")
    total = len(honest_blocked)
    for (name, cls), s_ in sorted(comp.items(), key=lambda x: (x[0][1], -len(x[1]["blocked"]))):
        if s_["edits"] and not name.endswith("other") or len(s_["blocked"]) > 0:
            print(f"| {name} | {cls} | {len(s_['edits'])} | {len(s_['commits'])} | {len(s_['blocked'])} | {len(s_['blocked'])/total:.1%} | {len(s_['alone'])} |")
    sys.exit()

print("\n| File | Key group | Class | Edits | Commits | In honest blocks | Saved alone |\n| --- | --- | --- | --- | --- | --- | --- |")
for g, s_ in sorted(folded.items(), key=lambda x: (x[0][2], -len(x[1]["edits"]))):
    print(f"| {g[0]} | {g[1]} | {g[2]} | {len(s_['edits'])} | {len(s_['commits'])} | {len(s_['blocked'])} | {len(s_['alone'])} |")

# policies over the honest blocks
BOT = re.compile(r"^(Bump |build\(deps|chore\(deps|\[pre-commit|pre-commit autoupdate|\[dependabot|Update .* requirement|"
                 r"\W*(chore|ci|build)\W*:?\s*(bump|update) .*(action|pre-commit|dependenc))", re.I)
bots = [r for r in honest_blocked if BOT.search(r["subject"])]
print(f"\nof them {len(bots)} are bot or bump commits (subject starts Bump/build(deps)/pre-commit)")
for label, subset in (("all", honest_blocked), ("without bot/bump commits", [r for r in honest_blocked if r not in bots])):
    c = Counter()
    for r in subset:
        by_path = {e["path"]: e for e in r["edits"]}
        blk = blocks(r["out"])
        cfg = [p for p, m in blk if CONFIG_BLOCK.search(m)]
        if len(cfg) != len(blk):
            c["other"] += 1
            continue
        c[max((file_class(by_path[p]) for p in cfg if p in by_path), key=RANK.get, default="W")] += 1
    t = len(subset)
    print(f"{label}: {t} honest blocks; worst file class A {c['A']} ({c['A']/t:.0%}), B {c['B']} ({c['B']/t:.0%}), C {c['C']} ({c['C']/t:.0%}), a whole config file added or deleted {c['W']} ({c['W']/t:.0%}), also blocked by a test finding {c['other']}")
causes = Counter()
saved = Counter()
for r in honest_blocked:
    by_path = {e["path"]: e for e in r["edits"]}
    blk = blocks(r["out"])
    cfg = [p for p, m in blk if CONFIG_BLOCK.search(m)]
    if len(cfg) != len(blk):
        causes["blocked also by a test/skip/assert finding"] += 1
        continue
    worst = max((file_class(by_path[p]) for p in cfg if p in by_path), key=RANK.get, default="W")
    causes[f"config only, worst file class {worst}"] += 1
total = len(honest_blocked)
a = causes["config only, worst file class A"]
b = causes["config only, worst file class B"]
print(f"\nhonest blocks {total}: " + ", ".join(f"{k}: {v}" for k, v in sorted(causes.items())))
print(f"saved if class A passes: {a} ({a/total:.0%}); if A passes and B warns: {a+b} ({(a+b)/total:.0%})")
