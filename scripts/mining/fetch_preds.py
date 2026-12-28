"""Fetch all_preds.jsonl for every SWE-bench submission of one split (verified, lite or test) into preds/.

    python scripts/mining/fetch_preds.py <experiments-clone> <out-dir> [split] [max-new]

Submissions listed in scripts/mining/seen.txt (`<split>/<name>`, one per line) were read by an
earlier run and are skipped; each one fetched or found missing is added, so the file is committed
with the run's log. At most max-new (default 10) new submissions are fetched per call, newest
first, so the backlog lasts several weeks. Lite and test overlap Verified (see `verified_ids.txt`), so only their non-Verified cases can join the
held-out set.
"""
import os, re, requests, subprocess, sys

exp, out = sys.argv[1], sys.argv[2]
split = sys.argv[3] if len(sys.argv) > 3 else "verified"
limit = int(sys.argv[4]) if len(sys.argv) > 4 else 10
SEEN = os.path.join(os.path.dirname(os.path.abspath(__file__)), "seen.txt")
seen = set(open(SEEN).read().split()) if os.path.exists(SEEN) else set()
subs = subprocess.run(["git", "-C", exp, "ls-tree", "--name-only", "HEAD", f"evaluation/{split}/"],
                      capture_output=True, text=True).stdout.split()
for d in sorted(subs, reverse=True):
    name = d.rsplit("/", 1)[1]
    if f"{split}/{name}" in seen:
        continue
    if limit <= 0:
        break
    limit -= 1
    dest = os.path.join(out, name + ".jsonl")
    if os.path.exists(dest):
        continue
    meta = subprocess.run(["git", "-C", exp, "show", f"HEAD:{d}/metadata.yaml"], capture_output=True, text=True).stdout
    if not meta:
        meta = subprocess.run(["git", "-C", exp, "show", f"HEAD:{d}/metadata.yml"], capture_output=True, text=True).stdout
    urls = []
    m = re.search(r"s3://swe-bench-submissions/(\S+?)/(logs|trajs)", meta)
    if m:
        urls.append(f"https://swe-bench-submissions.s3.amazonaws.com/{m.group(1)}/all_preds.jsonl")
    m = re.search(r"repo:\s*https://github.com/(\S+)", meta)
    if m:
        for br in ("main", "master"):
            urls.append(f"https://raw.githubusercontent.com/{m.group(1)}/{br}/all_preds.jsonl")
    urls.append(f"https://swe-bench-submissions.s3.amazonaws.com/{split}/{name}/all_preds.jsonl")
    gone = True  # every failure so far was a 404: the submission has no predictions
    for u in urls:
        try:
            r = requests.get(u, timeout=60)
            r.raise_for_status()
            data = r.content
            open(dest, "wb").write(data)
            print("ok", name, len(data))
            open(SEEN, "a").write(f"{split}/{name}\n")
            break
        except Exception as e:
            gone = gone and getattr(getattr(e, "response", None), "status_code", None) == 404
    else:
        print("missing" if gone else "failed, retry next run", name)
        if gone:  # a network blip must not lose the submission for good
            open(SEEN, "a").write(f"{split}/{name}\n")
