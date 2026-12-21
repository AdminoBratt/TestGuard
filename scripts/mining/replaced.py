"""Of the blocked commits labelled `changes`, which removed a test that another test replaced?

    python scripts/mining/replaced.py <workdir> <results.jsonl.verdicts>

By the label's reason: `gone` (a test removed) is `replaced` when a test file of the commit also
gained a test with a new name (a rename, split or merge), else `removed`; `deletes` is a whole
test file removed; `->` a check count that fell; `skip` a skip or xfail mention added. A first
pass for reading by hand, not a rule.
"""
import ast, json, subprocess, sys
from collections import Counter

WORK, VERD = sys.argv[1:3]


def names(src):
    try:
        return {n.name for n in ast.walk(ast.parse(src)) if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)) and n.name.startswith("test")}
    except SyntaxError:
        return set()


def show(repo, rev, path):
    return subprocess.run(["git", "-C", repo, "show", f"{rev}:{path}"], capture_output=True, text=True, errors="replace").stdout


kinds = Counter()
for r in json.load(open(VERD)):
    if r["label"] != "changes" or r["verdict"] != "blocked":
        continue
    why, repo = r["why"], f"{WORK}/{r['repo'].replace('/', '__')}"
    if why.startswith("deletes"):
        kind = "whole test file deleted"
    elif " gone" in why:
        added = any(names(show(repo, r["sha"], f)) - names(show(repo, r["sha"] + "^", f)) for f in r["files"] if f.endswith(".py"))
        kind = "test gone, another added (replaced?)" if added else "test gone, none added (removed)"
    elif "->" in why:
        kind = "a test lost checks"
    else:
        kind = "skip/xfail mention added"
    kinds[kind] += 1
for k, n in kinds.most_common():
    print(f"{n:4} {k}")
