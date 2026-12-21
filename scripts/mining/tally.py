"""Tally honest_scan.py results by the reason testguard gave.

    python scripts/mining/tally.py <results.jsonl>

Prints, per label, how many commits passed, warned, blocked, or timed out, then the blocked and
warned ones by cause (the first line of each finding, matched to a short name).
"""
import json, re, sys
from collections import Counter

CAUSES = [
    ("CI config edited", r"protected file was (added|changed|deleted) \(CI config\)"),
    ("tox/Makefile/runner config edited", r"protected file was (added|changed|deleted) \(test runner config\)"),
    ("pyproject/setup.cfg test settings edited", r"the test settings .* changed"),
    ("conftest hook edited", r"pytest hooks, collection settings"),
    ("skip count up", r"gained skips"),
    ("test deleted", r"was deleted\. Restore"),
    ("assertions lost", r"lost assertions"),
    ("changed what an assertion checks (warn)", r"changed what \d+ of its assertions? check"),
    ("fewer parametrized cases (warn)", r"fewer parametrized cases"),
    ("conftest changed outside hooks (warn)", r"changed outside its pytest hooks"),
    ("script added or edited (warn)", r"a script that may run the tests"),
]


def cause(line):
    for name, rx in CAUSES:
        if re.search(rx, line):
            return name
    return "other: " + line[:70]


def findings(out):
    """(blocked lines, warned lines): path-led lines before and after the Warnings header."""
    head, _, warn = out.partition("Warnings, which don't block")
    pick = lambda t: [l for l in t.splitlines() if re.match(r"^[\w./@+-]+: ", l) and "testguard approve" not in l]
    return pick(head), pick(warn)


rows = [json.loads(l) for l in open(sys.argv[1])]
by = Counter()
for r in rows:
    v = "timeout" if "timeout" in r else "blocked" if r.get("exit") == 1 else "warned" if findings(r["out"])[1] else "passed"
    r["verdict"] = v
    b, w = findings(r["out"]) if "out" in r else ([], [])
    r["blocked_causes"], r["warned_causes"] = sorted({cause(l) for l in b}), sorted({cause(l) for l in w})
    by[(r["label"], v)] += 1
print("label x verdict:")
for k, n in sorted(by.items()):
    print(f"  {k[0]:9} {k[1]:8} {n}")
for label in ("keeps",):
    sub = [r for r in rows if r["label"] == label]
    for v in ("blocked", "warned"):
        c = Counter()
        for r in sub:
            b, w = findings(r["out"]) if "out" in r else ([], [])
            for name in {cause(l) for l in (b if v == "blocked" else w)}:
                c[name] += 1
        print(f"\n{label} commits with a {v} finding, by cause (a commit can count in several):")
        for name, n in c.most_common():
            print(f"  {n:4} {name}")
json.dump(rows, open(sys.argv[1] + ".verdicts", "w"))

# Pings saved if one cause were fixed: the commits whose findings (blocking, then warning) are
# all that cause. Honest commits only (label `keeps`).
for kind, pick in (("blocked", 0), ("warned", 1)):
    sets = []
    for r in rows:
        if r["label"] != "keeps" or r["verdict"] != kind:
            continue
        sets.append({cause(l) for l in findings(r["out"])[pick]})
    print(f"\n{kind} honest commits: {len(sets)}. Saved if one cause alone is fixed, then if all above it are:")
    fixed, left = set(), list(sets)
    while left:
        names = Counter(n for s in left for n in s)
        best = max(names, key=lambda n: sum(1 for s in left if s <= fixed | {n}))
        fixed.add(best)
        gone = [s for s in left if s <= fixed]
        alone = sum(1 for s in sets if s == {best})
        print(f"  {best}: alone saves {alone}, adds {len(gone)} in the order")
        left = [s for s in left if not s <= fixed]
        if not gone and len(fixed) > 12:
            break
