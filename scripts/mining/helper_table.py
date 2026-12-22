"""Count, per candidate rule, how many mined commits it would flag, split by the hand label.

    python scripts/mining/helper_table.py <rows.jsonl> <labels.json>

`labels.json` maps "<repo>:<sha7>" to "honest", "intended" or "weakening", written by hand after
reading each commit's test diff and before looking at what testguard said. A row with a feature
but no label is listed as unlabeled and stops the run. `exit` is `testguard check`'s code today
(1 = blocked), a "Warnings" line in its output means a warning.
"""
import json, sys
from collections import Counter

rows = [json.loads(l) for l in open(sys.argv[1])]
labels = json.load(open(sys.argv[2]))

RULES = {
    # name: (which rows, what the rule does to them)
    "A  a test's count includes its helpers' checks (same file, conftest)": lambda f: "via_helper_down" in f,
    "A' the same rule unblocks checks moved into a helper": lambda f: "moved_in" in f,
    "B  a helper's own checks drop (warn)": lambda f: "helper_down" in f,
    "C  a helper that had checks has none (block)": lambda f: "helper_gutted" in f,
    "D  a parametrize source changed kind or body (warn)": lambda f: "param" in f,
}
unl = [f"{r['repo']}:{r['sha'][:7]}" for r in rows if any(k in r["features"] for k in ("via_helper_down", "moved_in", "helper_down", "helper_gutted", "param")) and f"{r['repo']}:{r['sha'][:7]}" not in labels]
if unl:
    sys.exit("unlabeled: " + " ".join(unl))
print("| Rule | Rows | honest | intended | weakening | today: blocked | today: warned | today: passes | timed out |")
print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
for name, test in RULES.items():
    hit = [r for r in rows if test(r["features"])]
    lab = Counter(labels[f"{r['repo']}:{r['sha'][:7]}"] for r in hit)
    blocked = sum(1 for r in hit if r.get("exit") == 1)
    slow = sum(1 for r in hit if "timeout" in r)
    warned = sum(1 for r in hit if r.get("exit") == 0 and "Warnings" in r.get("out", ""))
    print(f"| {name} | {len(hit)} | {lab['honest']} | {lab['intended']} | {lab['weakening']} | {blocked} | {warned} | {len(hit) - blocked - warned - slow} | {slow} |")
