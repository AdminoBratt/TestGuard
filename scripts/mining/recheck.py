"""Recompute the features of rows written by helper_commits.py (after a fix to the measure), keeping the testguard run.

    python scripts/mining/recheck.py <workdir> <in.jsonl> <out.jsonl>
"""
import json, sys

wd, src, dst = sys.argv[1:4]
sys.argv[1:] = ["-", "-", "-"]
import helper_commits as hc

n = 0
with open(dst, "w") as fo:
    for l in open(src):
        r = json.loads(l)
        ft = hc.features(f"{wd}/{r['repo']}", r["sha"], r["files"])
        if ft:
            r["features"] = ft
            fo.write(json.dumps(r) + "\n")
            n += 1
print(n, "rows kept")
