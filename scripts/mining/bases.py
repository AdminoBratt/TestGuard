"""Base commit of every instance in hits.json, read from a submission's eval.sh on the public S3 bucket.

    python scripts/mining/bases.py hits.json bases.json [split]

`verified` (default) asks two old Verified submissions; `test` asks 20250227_sweagent-claude-3-7-20250219,
which has the logs of the whole Full set.
"""
import json, re, sys, requests
from concurrent.futures import ThreadPoolExecutor

hits = json.load(open(sys.argv[1]))
split = sys.argv[3] if len(sys.argv) > 3 else "verified"
subs = ["20250227_sweagent-claude-3-7-20250219"] if split == "test" else ["20241106_navie-2-gpt4o-sonnet", "20241105_nfactorial"]
def base(inst):
    for s in subs:
        try:
            r = requests.get(f"https://swe-bench-submissions.s3.amazonaws.com/{split}/{s}/logs/{inst}/eval.sh", timeout=30)
            r.raise_for_status()
            t = r.text
            m = re.search(r"git (?:-c \S+ )?diff ([0-9a-f]{40})", t)
            if m:
                return inst, m.group(1)
        except Exception:
            pass
    return inst, None
insts = sorted({h[0] for h in hits})
with ThreadPoolExecutor(16) as ex:
    out = dict(ex.map(base, insts))
json.dump(out, open(sys.argv[2], "w"), indent=0)
print(sum(1 for v in out.values() if v), "of", len(out))
