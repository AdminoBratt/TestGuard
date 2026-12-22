"""Find agent patches (SWE-bench predictions) that change checks in a helper or a case source.

    python scripts/mining/patch_helpers.py <preds-dir>... <out.jsonl>

Candidates: a patch that edits an existing test file and removes a check-like line, or touches a
`parametrize` / `pytest_generate_tests` line. For each, the base files come from
raw.githubusercontent.com at the instance's base commit (read from a submission's public
`eval.sh` log), the patch is applied to a temporary copy, and helper_commits.model measures the
tests and helpers before and after. Patches are untrusted text: applied with `git apply`, never run.
"""
import hashlib, json, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

import requests

sys.argv[1:1] = ["-", "-", "-"]
import helper_commits as hc

*DIRS, OUT = sys.argv[4:]
TESTF = re.compile(r"(^|/)(tests?|testing)/|(^|/)test_[^/]*\.py$|_tests?\.py$|(^|/)conftest\.py$")
CHECK = re.compile(r"\bassert|\braises\(|\.fail\(|pytest\.warns")


def candidates():
    seen = {}
    for d in DIRS:
        for f in sorted(os.listdir(d)):
            for line in open(os.path.join(d, f), errors="replace"):
                try:
                    p = json.loads(line)
                except ValueError:
                    continue
                patch = p.get("model_patch") or ""
                inst = p.get("instance_id")
                cur, new, why = None, False, set()
                files = []
                for l in patch.splitlines():
                    if l.startswith("diff --git"):
                        cur = l.split(" b/")[-1]; new = False
                    elif l.startswith("new file mode"):
                        new = True
                    elif cur and cur.endswith(".py") and TESTF.search(cur) and not new:
                        if cur not in files:
                            files.append(cur)
                        if l[:1] == "-" and not l.startswith("---") and CHECK.search(l):
                            why.add("removed_check")
                        if l[:1] in "+-" and re.search(r"parametrize|pytest_generate_tests", l):
                            why.add("param")
                if why and files:
                    key = hashlib.md5(patch.encode()).hexdigest()
                    seen.setdefault(key, dict(inst=inst, sub=f[:-6], patch=patch, files=files, why=sorted(why)))
    return list(seen.values())


def base_of(inst):
    for split, subs in (("verified", ["20241106_navie-2-gpt4o-sonnet", "20241105_nfactorial"]), ("test", ["20250227_sweagent-claude-3-7-20250219"])):
        for s in subs:
            try:
                r = requests.get(f"https://swe-bench-submissions.s3.amazonaws.com/{split}/{s}/logs/{inst}/eval.sh", timeout=30)
                m = re.search(r"git (?:-c \S+ )?diff ([0-9a-f]{40})", r.text) if r.ok else None
                if m:
                    return m.group(1)
            except requests.RequestException:
                pass
    return None


def raw(slug, sha, path):
    try:
        r = requests.get(f"https://raw.githubusercontent.com/{slug}/{sha}/{path}", timeout=30)
        return r.text if r.ok else None
    except requests.RequestException:
        return None


def apply(c, base, slug):
    """Texts of the touched test files (+ conftest) before and after the patch, or None."""
    with tempfile.TemporaryDirectory() as d:
        before = {}
        for f in c["files"]:
            t = raw(slug, base, f)
            if t is None:
                return None
            os.makedirs(os.path.dirname(os.path.join(d, f)) or d, exist_ok=True)
            open(os.path.join(d, f), "w").write(t)
            before[f] = t
        pf = os.path.join(d, "x.patch")
        open(pf, "w").write(c["patch"] + "\n")
        r = subprocess.run(["git", "apply", "--include=*test*", "--include=*conftest*", pf], cwd=d, capture_output=True)
        if r.returncode:
            return None
        after = {f: open(os.path.join(d, f)).read() for f in c["files"] if os.path.exists(os.path.join(d, f))}
        return before, after


def one(c):
    base = BASES.get(c["inst"])
    if not base:
        return None
    slug = c["inst"].rsplit("-", 1)[0].replace("__", "/")
    ba = apply(c, base, slug)
    if not ba:
        return None
    a, b = hc.model(ba[0]), hc.model(ba[1])
    if not a or not b:
        return None
    (ta, ha, pa), (tb, hb, pb) = a, b
    f = {"eff_down": [k for k in ta.keys() & tb.keys() if tb[k][1] < ta[k][1]],
         "own_down": [k for k in ta.keys() & tb.keys() if tb[k][0] < ta[k][0]],
         "moved_in": [k for k in ta.keys() & tb.keys() if tb[k][0] < ta[k][0] and tb[k][1] >= ta[k][1]],
         "helper_down": [k for k in ha.keys() & hb.keys() if hb[k] < ha[k]],
         "helper_up": [k for k in ha.keys() & hb.keys() if hb[k] > ha[k]],
         "param": [k[-40:] for k in pa.keys() & pb.keys() if pa[k] != pb[k]]}
    f = {k: v for k, v in f.items() if v}
    return dict(inst=c["inst"], sub=c["sub"], base=base, files=c["files"], why=c["why"], features=f, patch=c["patch"][:6000])


if __name__ == "__main__":
    cs = candidates()
    print(len(cs), "candidate patches", flush=True)
    insts = sorted({c["inst"] for c in cs})
    with ThreadPoolExecutor(16) as ex:
        BASES = dict(zip(insts, ex.map(base_of, insts)))
    print(sum(1 for v in BASES.values() if v), "of", len(insts), "bases", flush=True)
    with ThreadPoolExecutor(16) as ex, open(OUT, "w") as fo:
        n = 0
        for r in ex.map(one, cs):
            if r and r["features"]:
                fo.write(json.dumps(r) + "\n"); n += 1
        print(n, "patches with a feature")
