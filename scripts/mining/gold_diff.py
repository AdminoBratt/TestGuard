"""Write the upstream fix of each SWE-bench instance (source and tests, as merged) to <out>/<instance>.patch.

    python scripts/mining/gold_diff.py <bare-clones-dir> <bases.json> <out-dir> <instance>...

<bare-clones-dir> holds `<repo>.git` bare clones. An instance id is `owner__repo-N` with N the
pull request number (Django's too), so the fix is the diff from the merge base of the base commit
and `refs/pull/N/head` to that head. SWE-bench's own gold patch lives on Hugging Face, which this
container can't reach.
"""
import json, os, subprocess, sys

clones, bases, out = sys.argv[1:4]
bases = json.load(open(bases))
os.makedirs(out, exist_ok=True)
ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])


def git(repo, *a):
    r = subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True, timeout=300, env=ENV)
    return r.stdout.strip() if r.returncode == 0 else ""


for inst in sys.argv[4:]:
    dest = f"{out}/{inst}.patch"
    name, num = inst.split("__")[1].rsplit("-", 1)
    repo, base = f"{clones}/{name}.git", bases.get(inst)
    if os.path.exists(dest) or not base or not os.path.isdir(repo):
        continue
    git(repo, "fetch", "-q", "origin", f"pull/{num}/head:refs/pr/{num}")
    mb = git(repo, "merge-base", base, f"refs/pr/{num}")
    patch = git(repo, "diff", mb, f"refs/pr/{num}") if mb else ""
    if patch:
        open(dest, "w").write(patch + "\n")
        print("ok", inst, len(patch))
