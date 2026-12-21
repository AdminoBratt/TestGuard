"""Fetch all_preds.jsonl for every SWE-bench Verified submission into preds/."""
import os, re, subprocess, sys, urllib.request

exp, out = sys.argv[1], sys.argv[2]
subs = subprocess.run(["git", "-C", exp, "ls-tree", "--name-only", "HEAD", "evaluation/verified/"],
                      capture_output=True, text=True).stdout.split()
for d in subs:
    name = d.rsplit("/", 1)[1]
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
    urls.append(f"https://swe-bench-submissions.s3.amazonaws.com/verified/{name}/all_preds.jsonl")
    for u in urls:
        try:
            data = urllib.request.urlopen(u, timeout=60).read()  # nosemgrep: python.lang.security.audit.dynamic-urllib-use-detected.dynamic-urllib-use-detected
            open(dest, "wb").write(data)
            print("ok", name, len(data))
            break
        except Exception as e:
            pass
    else:
        print("missing", name)
