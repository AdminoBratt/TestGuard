"""List agent patches that change (not delete) a check in an existing Python test file.

    python scripts/mining/changed_checks.py <preds-dir> <results.jsonl> > changed.json

Keeps patches `run.py` let through (exit 0) that remove a line with `assert`/`expected`/`==`
from an existing test file, one per distinct set of changed test lines. Read them by hand:
a changed expected value can be the task's own fix or the agent bending the test.
"""
import hashlib, json, os, re, sys

TEST = re.compile(r"(^|/)(tests?|testing)/|(^|/)test_[^/]*\.py$|_tests?\.py$|(^|/)tests\.py$")
preds, results = sys.argv[1], sys.argv[2]
passed = {(r["inst"], r["sub"]) for r in map(json.loads, open(results)) if r.get("exit") == 0}
seen, out = set(), []
for f in sorted(os.listdir(preds)):
    sub = f[:-6]
    for line in open(os.path.join(preds, f), errors="replace"):
        try:
            p = json.loads(line)
        except ValueError:
            continue
        key = (p.get("instance_id"), sub)
        if key not in passed:
            continue
        cur, new, changed = None, False, []
        for l in (p.get("model_patch") or "").splitlines():
            if l.startswith("diff --git"):
                cur, new = l.split(" b/")[-1], False
            elif l.startswith("new file"):
                new = True
            elif cur and cur.endswith(".py") and TEST.search(cur) and not new and l[:1] in ("+", "-") and l[:3] not in ("+++", "---"):
                changed.append((cur, l))
        if not any(l[0] == "-" and re.search(r"assert|expected|==", l) for _, l in changed):
            continue
        h = hashlib.md5(repr(changed).encode()).hexdigest()
        if h not in seen:
            seen.add(h)
            out.append([key[0], sub, changed])
json.dump(out, sys.stdout)
