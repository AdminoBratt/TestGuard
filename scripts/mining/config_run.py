"""Run testguard on every commit collected by config_edits.py, and label it honest or not.

    python scripts/mining/config_run.py <testguard-bin> <workdir> <edits.jsonl> <out.jsonl>

Each commit gets `testguard check <commit>^` (60 s limit) from a checkout of the commit, and
the same `keeps`/`changes` label as honest_scan.py (every test function kept, no check lost, no
skip added; a commit with no test file touched is `keeps`). One worker per repo.
"""
import json, os, subprocess, sys, time
from multiprocessing import Pool

import honest_scan as hs

TG, WORK, EDITS, OUT = sys.argv[1:5]


def run(rows):
    done = []
    for r in rows:
        repo = os.path.join(WORK, r["repo"].replace("/", "_"))
        hs.git(repo, "reset", "-q", "--hard"); hs.git(repo, "clean", "-qfdx")
        hs.git(repo, "checkout", "-q", "-f", r["sha"])
        r["label"], r["why"] = hs.label(repo, r["sha"], r["files"])
        t = time.time()
        try:
            p = subprocess.run([TG, "check", f"{r['sha']}^"], cwd=repo, env=hs.ENV, capture_output=True, text=True, timeout=hs.LIMIT_S)
            r.update(exit=p.returncode, out=p.stdout[-3000:], err=p.stderr[-300:])
        except subprocess.TimeoutExpired:
            r.update(timeout=hs.LIMIT_S)
        r["secs"] = round(time.time() - t, 2)
        done.append(r)
    return done


if __name__ == "__main__":
    by = {}
    for l in open(EDITS):
        r = json.loads(l)
        by.setdefault(r["repo"], []).append(r)
    with open(OUT, "w") as out, Pool(4) as pool:
        for rows in pool.imap_unordered(run, by.values()):
            for r in rows:
                out.write(json.dumps(r) + "\n")
            out.flush()
