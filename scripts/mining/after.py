"""Check out a hit's after state in its repo: python3 after.py <inst> <sub-prefix>"""
import json, os, subprocess, sys
M = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
inst, subp = sys.argv[1], sys.argv[2]
env = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])
base = json.load(open(f"{M}/bases.json"))[inst]
repo = f"{M}/repos/{inst.split('__')[1].rsplit('-',1)[0]}"
for f in os.listdir(f"{M}/preds"):
    if not f.startswith(subp): continue
    for line in open(f"{M}/preds/{f}", errors="replace"):
        try: p = json.loads(line)
        except Exception: continue
        if p.get("instance_id") == inst:
            g = lambda *a: subprocess.run(["git", "-C", repo, *a], env=env, capture_output=True, text=True)
            g("reset", "-q", "--hard"); g("clean", "-qfdx"); g("checkout", "-q", "-f", "-B", "tgbase", base)
            print(subprocess.run(["git", "-C", repo, "apply", "-"], input=p["model_patch"], env=env, capture_output=True, text=True).returncode, repo)
