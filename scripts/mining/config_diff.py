"""For each blocked honest commit that touched config, show whether the config diff touches test selection.

    python scripts/mining/config_diff.py <workdir> <results.jsonl.verdicts>

A config line is `selecting` if it matches words that decide which tests run or how a failure is
judged (addopts, testpaths, deselect, -k, --ignore, markers, filterwarnings, skip, xfail,
fail_under, continue-on-error, a pytest/tox command). Everything else (Python version lists,
dependency pins, lint and type-check settings, publish steps) is `other`. A first pass for
reading by hand, not a rule.
"""
import json, re, subprocess, sys
WORK, VERD = sys.argv[1:3]
SEL = re.compile(r"addopts|testpaths|deselect|\s-k\s|--ignore|norecursedirs|python_files|python_classes|filterwarnings|markers|skip|xfail|maxfail|fail_under|fail-under|continue-on-error|--cov|pytest|\[tool\.coverage|\bomit\b|exclude|commands|\brun:|\bif:", re.I)
CFG = re.compile(r"(^|/)(tox\.ini|pytest\.ini|setup\.cfg|pyproject\.toml|noxfile\.py|Makefile|\.travis\.yml|\.github/workflows/.*|conftest\.py)$")
for r in json.load(open(VERD)):
    if r["label"] != "keeps" or r["verdict"] != "blocked":
        continue
    repo = f"{WORK}/{r['repo'].replace('/', '__')}"
    d = subprocess.run(["git", "-C", repo, "show", "--format=", "-U0", r["sha"], "--", *[f for f in r["files"] if CFG.search(f)]], capture_output=True, text=True).stdout
    lines = [l[1:].strip() for l in d.splitlines() if l[:1] in "+-" and l[:3] not in ("+++", "---") and l[1:].strip()]
    sel = [l for l in lines if SEL.search(l)]
    print(f"{r['repo'].split('/')[1]:12} {r['sha'][:7]} {'SELECTING' if sel else 'other    '} {len(lines):3} lines  {r['subject'][:50]}")
    for l in sel[:3]:
        print("      ", l[:110])
