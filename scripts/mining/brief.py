"""Brief view of hits [start:end]: findings and changed lines in the flagged test files."""
import json, os, re, sys
M = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rows = json.load(open(f"{M}/test_hits.json")); a, b = int(sys.argv[1]), int(sys.argv[2])
want = {(i, s) for i, s, _ in rows[a:b]}
pm = {}
for f in os.listdir(f"{M}/preds"):
    s = f[:-6]
    for line in open(f"{M}/preds/{f}", errors="replace"):
        try: p = json.loads(line)
        except Exception: continue
        if (p.get("instance_id"), s) in want: pm[(p["instance_id"], s)] = p.get("model_patch") or ""
for n, (i, s, f) in enumerate(rows[a:b], a):
    print(f"\n### {n} {i} {s[:28]}")
    files = set()
    for l in f:
        m = re.search(r"test `([^`]*)` (was deleted|lost assertions \(\d+ before, \d+ now\)|gained skips[^,]*)", l)
        print("  F:", m.group(1)[-60:], m.group(2)) if m else print("  F:", l[:100])
        files.add(l.split(":")[0])
    cur, shown = None, 0
    for l in pm[(i, s)].splitlines():
        if l.startswith("diff --git"): cur = l.split(" b/")[-1]; continue
        if cur in files and l[:1] in "+-" and not l.startswith(("+++", "---")) and l[1:].strip() and shown < int(os.environ.get("N", 14)):
            print("   ", l[:110]); shown += 1
