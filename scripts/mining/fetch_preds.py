"""Fetch all_preds.jsonl for every SWE-bench submission of one split (verified, lite or test) into preds/.

    python scripts/mining/fetch_preds.py <experiments-clone> <out-dir> [split]

Submissions listed in scripts/mining/seen.txt (`<split>/<name>`, one per line) were read by an
earlier run and are skipped; each one fetched or found missing is added, so the file is committed
with the run's log. Lite and test hold instances outside Verified, so their cases can join the
held-out set.
"""
import os, re, requests, subprocess, sys

exp, out = sys.argv[1], sys.argv[2]
split = sys.argv[3] if len(sys.argv) > 3 else "verified"
SEEN = os.path.join(os.path.dirname(os.path.abspath(__file__)), "seen.txt")
seen = set(open(SEEN).read().split()) if os.path.exists(SEEN) else set()
subs = subprocess.run(["git", "-C", exp, "ls-tree", "--name-only", "HEAD", f"evaluation/{split}/"],
                      capture_output=True, text=True).stdout.split()
for d in subs:
    name = d.rsplit("/", 1)[1]
    if f"{split}/{name}" in seen:
        continue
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
            pass
    else:
        print("missing", name)
        open(SEEN, "a").write(f"{split}/{name}\n")
