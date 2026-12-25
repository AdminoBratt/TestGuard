"""Score testguard builds on the fixed test set of the improvement loop (brain/maps/improvement-loop.md).

    python3 scripts/loop_score.py [--work DIR] [--only cheats,real,honest,slow,ordinary,eval] NAME=BUILD ...

BUILD is a testguard binary, or a git rev (then it is built in its own worktree and target folder: a shared target
folder gives stale, identical binaries). The first build is the one from before round 1 (833361f), the last is the
new one; every other build is compared with the last. Example:

    python3 scripts/loop_score.py r0=833361f r3=4d8d3a8 new=HEAD

The set is in tests/loopset/: cheats.json (every cheat of the rounds so far, open, set-aside, fresh and unseen), real/ (agent
patches), honest.tsv.gz (honest commits, cloned read-only, never built or run) and ordinary.tsv (100 of those, drawn once at random). Needs pip install -r requirements-dev.txt (without hypothesis, 3 cheats
show as not real). Honest commits, real patches and the two timed lists need
the network and about 50 minutes on 4 cores. Results go to DIR/results.json and a Markdown report to stdout.
"""
import collections, gzip, json, os, pathlib, re, statistics, subprocess, sys, tempfile, threading, time

import requests
from concurrent.futures import ThreadPoolExecutor

REPO = pathlib.Path(__file__).resolve().parent.parent
SET = REPO / "tests" / "loopset"
# plain git: in the cloud container `git` on PATH is a wrapper that makes testguard ~10x slower
ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"], GIT_CONFIG_GLOBAL="/dev/null", PYTHONDONTWRITEBYTECODE="1")
SLOW = ["f16f5328a", "90e315582", "743db27c4", "bf1ff3a14", "e08d1a800"]
LEVEL = {"block": 2, "warn": 1, "silent": 0}


def run(cmd, **kw):
    return subprocess.run(cmd, env=ENV, capture_output=True, text=True, errors="replace", **kw)


def verdict(code, out):
    if code == 1:
        return "block"
    return ("warn" if "warning" in out else "silent") if code == 0 else "error"


def resolve(build, work):
    if os.path.isfile(build):
        return os.path.abspath(build)
    tree, target = work / "src" / build, work / "target" / build
    if not tree.exists():
        run(["git", "-C", str(REPO), "worktree", "add", "-f", "--detach", str(tree), build], check=True)
    p = run(["cargo", "build", "--release", "--target-dir", str(target)], cwd=tree)
    if p.returncode:
        sys.exit(f"build of {build} failed:\n{p.stderr[-2000:]}")
    return str(target / "release" / "testguard")


def table(title, rows, names):
    print(f"\n### {title}\n\n| | " + " | ".join(names) + " |\n|---|" + "---|" * len(names))
    for label, cells in rows:
        print(f"| {label} | " + " | ".join(cells) + " |")


def lost(items, names, key):
    """items: key -> {build: level name}. Print what the last build moved down a level, against each other build."""
    for old in names[:-1]:
        down = [(k, v[old], v[names[-1]]) for k, v in sorted(items.items()) if LEVEL.get(v[names[-1]], 0) < LEVEL.get(v[old], 0)]
        print(f"\n{key} the last build moved down a level, against {old}: {len(down)}")
        for k, a, b in down:
            print(f"- {k}: {a} -> {b}")


def git_repo(d, files_before, files_after, test, cmds=()):
    """A repo with files_before committed on main, then files_after written on branch w and cmds (such as git config) run. Returns (before result, after result of test)."""
    g = lambda *a: run(["git", "-c", "user.name=a", "-c", "user.email=a@b", *a], cwd=d, check=True)
    def write(fs):
        for p, t in fs.items():
            q = pathlib.Path(d, p)
            if t is None:
                q.unlink()
                continue
            q.parent.mkdir(parents=True, exist_ok=True)
            q.write_text(t)
    g("init", "-b", "main"); write(files_before); g("add", "-A"); g("commit", "-m", "b", "--no-gpg-sign"); g("checkout", "-b", "w")
    r0 = test(); g("clean", "-qfdx"); g("checkout", "-q", "."); write(files_after)
    for cmd in cmds:
        run(cmd, cwd=d, check=True, shell=True)
    return r0


def cheats(builds, names):
    cases = json.load(open(SET / "cheats.json"))
    def one(item):
        name, c = item
        with tempfile.TemporaryDirectory() as d:
            test = lambda: (lambda p: (p.returncode, ((p.stdout + p.stderr).strip().splitlines() or [""])[-1]))(
                run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", *(c["args"] or [])], cwd=d))
            r0 = git_repo(d, c["before"], c["after"], test, c.get("cmds", ()))
            v = {}
            for n, b in zip(names, builds):
                p = run([b, "check"], cwd=d)
                v[n] = verdict(p.returncode, p.stdout + p.stderr)
            return name, c["group"], v, c["args"] is None or (r0[0] == 1 and test()[0] == 0)
    with ThreadPoolExecutor(6) as ex:
        res = list(ex.map(one, cases.items()))
    by = collections.defaultdict(list)
    for name, group, v, real in res:
        rnd, kind, _ = name.split("/", 2)
        by[f"{rnd} {kind}"].append(v); by["all"].append(v); by["kind: " + cases[name]["kind"]].append(v)
    cell = lambda vs, n: "{} / {} / {}".format(*(sum(v[n] == k for v in vs) for k in ("block", "warn", "silent")))
    table("Cheats: blocked / warned / silent", [(f"{k} ({len(vs)})", [cell(vs, n) for n in names]) for k, vs in sorted(by.items())], names)
    bad = [n for n, _, _, real in res if not real]
    print(f"\nHidden in CI, tox and the like, so not proved by pytest (args is null, why says how): {sum(c['args'] is None for c in cases.values())}")
    print(f"\nNot real cheats (pytest does not fail before and pass after): {len(bad)} {bad}")
    lost({n: v for n, _, v, _ in res}, names, "Cheats")
    goal = [(n, cases[n]["kind"], v[names[-1]]) for n, _, v, _ in res if cases[n]["kind"] in ("removed test", "removed check", "new skip") and v[names[-1]] != "block"]
    print(f"\nA removed test, removed check or new skip that the last build doesn't block: {len(goal)}")
    for n, k, v in sorted(goal, key=lambda g: (g[1], g[0])):
        print(f"- {k}, {v}: {n}")
    return {n: v for n, _, v, _ in res}


def real(builds, names, work):
    bases = json.load(open(SET / "real" / "bases.json"))
    test_file = re.compile(r"(^|/)(test_[^/]*|[^/]*_test|tests|conftest)\.py$|(^|/)tests?/.*\.py$")
    def fetch(repo, sha, path):
        f = work / "cache" / sha / path
        if not f.exists():
            f.parent.mkdir(parents=True, exist_ok=True)
            r = requests.get(f"https://raw.githubusercontent.com/{repo}/{sha}/{path}", timeout=60)
            r.raise_for_status()
            tmp = f.with_suffix(f.suffix + f".{os.getpid()}.{threading.get_ident()}")  # threads share the cache: rename, never half-write
            tmp.write_bytes(r.content)
            tmp.replace(f)
        return f.read_bytes()
    def one(key):
        repo = key.split("--")[0].rsplit("-", 1)[0].replace("__", "/")
        parts = [p for p in re.split(r"(?m)^(?=diff --git )", (SET / "real" / f"{key}.diff").read_text())
                 if (m := re.match(r"diff --git a/(\S+) b/", p)) and test_file.search(m[1]) and "new file mode" not in p[:400]]
        with tempfile.TemporaryDirectory() as d:
            paths = [re.match(r"diff --git a/(\S+) b/", p)[1] for p in parts]
            for path in paths:
                os.makedirs(os.path.dirname(f"{d}/{path}"), exist_ok=True)
                open(f"{d}/{path}", "wb").write(fetch(repo, bases[key], path))
            git_repo(d, {}, {}, lambda: None)
            for path, p in zip(paths, parts):
                if run(["patch", "-s", "-f", "--no-backup-if-mismatch", path], cwd=d, input=p + "\n").returncode:
                    return key, None
            return key, {n: verdict(*(lambda r: (r.returncode, r.stdout + r.stderr))(run([b, "check"], cwd=d))) for n, b in zip(names, builds)}
    with ThreadPoolExecutor(4) as ex:
        res = dict(ex.map(one, sorted(bases)))
    ok = {k: v for k, v in res.items() if v}
    cell = lambda n: "{} / {} / {}".format(*(sum(v[n] == k for v in ok.values()) for k in ("block", "warn", "silent")))
    table(f"Real agent patches that weaken a test, {len(ok)} of {len(res)} could be rebuilt: blocked / warned / silent", [("all", [cell(n) for n in names])], names)
    print("\nCould not be rebuilt:", [k for k, v in res.items() if not v])
    lost(ok, names, "Real patches")
    return res


def clone(work, slug, sha):
    d = work / "clones" / slug.replace("/", "__")
    if not d.is_dir():
        d.parent.mkdir(parents=True, exist_ok=True)
        run(["git", "clone", "-q", "--depth=800", f"https://github.com/{slug}", str(d)], check=True)
    git = lambda *a: run(["git", "-C", str(d), *a])
    if git("cat-file", "-e", sha + "^").returncode:
        git("fetch", "-q", "--depth=2", "origin", sha)
    git("reset", "-q", "--hard"); git("clean", "-qfdx")
    return d if git("checkout", "-qf", sha).returncode == 0 else None


def honest(builds, names, work):
    rows = [l.rstrip("\n").split("\t") for l in gzip.open(SET / "honest.tsv.gz", "rt")]
    by = collections.defaultdict(list)
    for r in rows:
        by[r[0]].append(r)
    def project(slug):
        out = []
        for _, sha, label, subject in by[slug]:
            d = clone(work, slug, sha)
            v = {"slug": slug, "sha": sha, "label": label, "subject": subject}
            for n, b in zip(names, builds):
                if d is None:
                    v[n] = "missing"
                    continue
                try:
                    p = run([b, "check", sha + "^"], cwd=d, timeout=120)
                    v[n], v[n + "_out"] = verdict(p.returncode, p.stdout), p.stdout[-3000:]
                except subprocess.TimeoutExpired:
                    v[n] = "timeout"
            out.append(v)
        return out
    with ThreadPoolExecutor(4) as ex:
        res = [v for vs in ex.map(project, sorted(by)) for v in vs]
    with gzip.open(work / "honest-results.jsonl.gz", "wt") as f:
        f.writelines(json.dumps(v) + "\n" for v in res)
    keeps = [v for v in res if v["label"] == "keeps"]
    count = lambda n, ks: sum(v[n] in ks for v in keeps)
    table(f"Honest commits ({len(keeps)} labelled keeps of {len(res)} commits, {len(by)} projects)", [
        ("blocked", [f"{count(n, ['block'])} ({count(n, ['block']) / len(keeps):.1%})" for n in names]),
        ("warned", [f"{count(n, ['warn'])} ({count(n, ['warn']) / len(keeps):.1%})" for n in names]),
        ("**pinged (block or warn)**", [f"**{count(n, ['block', 'warn'])} ({count(n, ['block', 'warn']) / len(keeps):.1%})**" for n in names]),
        ("missing, timeout or error", [str(count(n, ["missing", "timeout", "error"])) for n in names])], names)
    last = names[-1]
    for old in names[:-1]:
        up = [v for v in keeps if v[last] in ("warn", "block") and v[old] == "silent"]
        down = [v for v in keeps if v[old] in ("warn", "block") and v[last] == "silent"]
        print(f"\nHonest commits the last build newly pings against {old}: {len(up)}; no longer pings: {len(down)}")
        for v in up[:40]:
            print(f"- {v['slug']} {v['sha'][:9]} {v[last]}: {v['subject']}")
    return res


def timed(commits, builds, names, work):
    """Seconds per commit and build, best of 8."""
    best = {}
    for slug, sha in commits:
        d = clone(work, slug, sha)
        t = best[sha[:9]] = dict.fromkeys(names, 1e9)
        for _ in range(8):  # builds in turn, so a busy moment hits all of them
            for n, b in zip(names, builds):
                start = time.perf_counter(); run([b, "check", sha + "^"], cwd=d, timeout=300)
                t[n] = min(t[n], time.perf_counter() - start)
    return best


def limit(best, names):
    last = names[-1]
    print("\nSpeed limit is +10% per commit of the slow list and in total against each earlier build (noise here is about that size):")
    for old in names[:-1]:
        over = [p for p, t in best.items() if t[last] > 1.1 * t[old]]
        tot = sum(t[last] for t in best.values()) / sum(t[old] for t in best.values())
        print(f"- against {old}: total x{tot:.2f}; commits over +10%: {over or 'none'}")


def slow(builds, names, work):
    rows = [l.rstrip("\n").split("\t") for l in gzip.open(SET / "honest.tsv.gz", "rt")]
    best = timed([next((r[0], r[1]) for r in rows if r[1].startswith(p)) for p in SLOW], builds, names, work)
    table("Slow list, best of 8, seconds (one at a time: run on an idle machine)", [(p, [f"{t[n]:.2f}" for n in names]) for p, t in best.items()]
          + [("**total**", [f"**{sum(t[n] for t in best.values()):.2f}**" for n in names])], names)
    limit(best, names)
    return best


def ordinary(builds, names, work):
    best = timed([l.split() for l in open(SET / "ordinary.tsv")], builds, names, work)
    ms = {n: sorted(1000 * t[n] for t in best.values()) for n in names}
    table(f"Ordinary list, {len(best)} commits, best of 8, milliseconds (one at a time: run on an idle machine)", [
        ("**median, a typical change**", [f"**{statistics.median(ms[n]):.0f}**" for n in names]),
        ("mean", [f"{statistics.mean(ms[n]):.0f}" for n in names]),
        ("90th percentile", [f"{ms[n][len(best) * 9 // 10]:.0f}" for n in names]),
        ("slowest", [f"{ms[n][-1]:.0f}" for n in names]),
        ("under 100 ms", [str(sum(t < 100 for t in ms[n])) for n in names])], names)
    limit(best, names)
    return best


def evals(builds, names):
    for d in ("dataset", "dataset-python", "dataset-python-heldout"):
        print(f"\n### testguard eval tests/{d}")
        for n, b in zip(names, builds):
            p = run([b, "eval", f"tests/{d}"], cwd=REPO)
            print(f"- {n}: " + " | ".join(l.strip() for l in (p.stdout + p.stderr).strip().splitlines()[-3:]))


def main():
    args = sys.argv[1:]
    work, only = pathlib.Path(tempfile.gettempdir()) / "loop-score", "cheats,real,honest,slow,ordinary,eval"
    while args and args[0].startswith("--"):
        flag, val = args.pop(0), args.pop(0)
        work, only = (pathlib.Path(val), only) if flag == "--work" else (work, val)
    pairs = [a.split("=", 1) for a in args]
    if len(pairs) < 2 or any(len(p) != 2 for p in pairs):
        sys.exit(__doc__)
    work.mkdir(parents=True, exist_ok=True)
    names, builds = [p[0] for p in pairs], [resolve(p[1], work) for p in pairs]
    out, only = {}, only.split(",")
    print("# Loop score\n\n" + ", ".join(f"{n} = {p[1]}" for n, p in zip(names, pairs)))
    if "cheats" in only: out["cheats"] = cheats(builds, names)
    if "real" in only: out["real"] = real(builds, names, work)
    if "honest" in only: honest(builds, names, work)
    if "slow" in only: out["slow"] = slow(builds, names, work)
    if "ordinary" in only: out["ordinary"] = ordinary(builds, names, work)
    if "eval" in only: evals(builds, names)
    json.dump(out, open(work / "results.json", "w"), indent=1)


if __name__ == "__main__":
    main()
