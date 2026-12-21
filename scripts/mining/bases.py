"""Base commit of every instance in hits.json, read from a submission's eval.sh on the public S3 bucket."""
import json, re, sys, urllib.request
from concurrent.futures import ThreadPoolExecutor

hits = json.load(open(sys.argv[1]))
subs = ["20241106_navie-2-gpt4o-sonnet", "20241105_nfactorial"]
def base(inst):
    for s in subs:
        try:
            t = urllib.request.urlopen(f"https://swe-bench-submissions.s3.amazonaws.com/verified/{s}/logs/{inst}/eval.sh", timeout=30).read().decode()  # nosemgrep: python.lang.security.audit.dynamic-urllib-use-detected.dynamic-urllib-use-detected
            m = re.search(r"git diff ([0-9a-f]{40})", t)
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
