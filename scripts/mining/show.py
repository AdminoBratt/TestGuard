"""Print the test-file part of a hit's patch: python3 show.py <inst> <sub-prefix> [maxlines]"""
import json, os, re, sys
M = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
inst, subp = sys.argv[1], sys.argv[2]; n = int(sys.argv[3]) if len(sys.argv) > 3 else 60
for f in os.listdir(f"{M}/preds"):
    if not f.startswith(subp): continue
    for line in open(f"{M}/preds/{f}", errors="replace"):
        try: p = json.loads(line)
        except Exception: continue
        if p.get("instance_id") != inst: continue
        out, keep = [], False
        for l in (p.get("model_patch") or "").splitlines():
            if l.startswith("diff --git"):
                keep = bool(re.search(r"tests?/|test_|_test\.py|conftest", l)); 
            if keep: out.append(l)
        print(f"== {inst} {f[:-6]} ({len(out)} lines)"); print("\n".join(out[:n]))
