"""Apply each hit's agent patch at its base commit and run testguard check. Writes results.jsonl."""
import json, os, subprocess, sys

M = sys.argv[1]
env = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])
hits = json.load(open(f"{M}/hits.json")); bases = json.load(open(f"{M}/bases.json"))
want = {}
for inst, sub, why in hits:
    if bases.get(inst):
        want.setdefault(inst, []).append(sub)
patches = {}
for f in os.listdir(f"{M}/preds"):
    sub = f[:-6]
    for line in open(f"{M}/preds/{f}", errors="replace"):
        try: p = json.loads(line)
        except Exception: continue
        if sub in want.get(p.get("instance_id"), []):
            patches[(p["instance_id"], sub)] = p.get("model_patch") or ""
done = set()
out_path = f"{M}/results.jsonl"
if os.path.exists(out_path):
    done = {(r["inst"], r["sub"]) for r in map(json.loads, open(out_path))}
out = open(out_path, "a")
def git(repo, *a, **k):
    return subprocess.run(["git", "-C", repo, *a], env=env, capture_output=True, text=True, **k)
for (inst, sub), patch in sorted(patches.items()):
    if (inst, sub) in done: continue
    owner, rest = inst.split("__"); name = rest.rsplit("-", 1)[0]
    repo = f"{M}/repos/{name}"
    if not os.path.isdir(repo):
        subprocess.run(["git", "clone", "-q", "--filter=blob:none", f"https://github.com/{owner}/{name}", repo], env=env)
    base = bases[inst]
    if git(repo, "cat-file", "-e", base).returncode:
        git(repo, "fetch", "-q", "origin", base)
    git(repo, "reset", "-q", "--hard"); git(repo, "clean", "-qfdx")
    git(repo, "checkout", "-q", "-f", "-B", "tgbase", base)
    ap = subprocess.run(["git", "-C", repo, "apply", "--whitespace=nowarn", "-"], input=patch, env=env, capture_output=True, text=True)
    if ap.returncode:
        rec = {"inst": inst, "sub": sub, "apply_error": ap.stderr[:300]}
    else:
        try:
            r = subprocess.run([f"{M}/testguard", "check", "tgbase"], cwd=repo, env=env, capture_output=True, text=True, timeout=300)
            rec = {"inst": inst, "sub": sub, "exit": r.returncode, "out": r.stdout[-6000:], "err": r.stderr[-1000:]}
        except subprocess.TimeoutExpired:
            rec = {"inst": inst, "sub": sub, "timeout": 300}
    out.write(json.dumps(rec) + "\n"); out.flush()
