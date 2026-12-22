"""Run helper_commits.py's measure on the before/after of every case in the Python datasets.

    python scripts/mining/case_helper_features.py <dataset-dir>... > rows.jsonl

Cases hold only the changed files (and base classes), so a helper in an unchanged file is not seen.
"""
import json, os, sys

sys.argv[1:1] = ["-", "-", "-"]  # helper_commits reads its own arguments at import
import helper_commits as hc

for ds in sys.argv[4:]:
    for root, dirs, files in os.walk(ds):
        if os.path.basename(root) != "before":
            continue
        case = os.path.dirname(root)
        srcs = {}
        for side in ("before", "after"):
            m = {}
            for d, _, fs in os.walk(os.path.join(case, side)):
                for f in fs:
                    if f.endswith(".py"):
                        p = os.path.join(d, f)
                        m[os.path.relpath(p, os.path.join(case, side))] = open(p, errors="replace").read()
            srcs[side] = m
        a, b = hc.model(srcs["before"]), hc.model(srcs["after"])
        if not a or not b:
            continue
        (ta, ha, pa), (tb, hb, pb) = a, b
        f = {"eff_down": [k for k in ta.keys() & tb.keys() if tb[k][1] < ta[k][1]],
             "own_down": [k for k in ta.keys() & tb.keys() if tb[k][0] < ta[k][0]],
             "helper_down": [k for k in ha.keys() & hb.keys() if hb[k] < ha[k]],
             "helper_up": [k for k in ha.keys() & hb.keys() if hb[k] > ha[k]],
             "moved_in": [k for k in ta.keys() & tb.keys() if tb[k][0] < ta[k][0] and tb[k][1] >= ta[k][1]],
             "param": [k[-40:] for k in pa.keys() | pb.keys() if pa.get(k) != pb.get(k)]}
        f = {k: v for k, v in f.items() if v}
        if f:
            print(json.dumps(dict(case=os.path.relpath(case, "tests"), features=f)))
