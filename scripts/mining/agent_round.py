"""Round 1 on public agent pull requests (brain/maps/agent-round-1.md has the rules).

    python scripts/mining/agent_round.py pick  <sample.jsonl>              # cloud or PC; needs pyarrow, huggingface_hub
    python scripts/mining/agent_round.py run   <sample.jsonl> <work-dir> <testguard>   # the PC; resumes by itself
    python scripts/mining/agent_round.py pack  <work-dir>                  # reading list and one case file per PR
    python scripts/mining/agent_round.py merge <work-dir>                  # labels and the numbers

pick reads AIDev (hao-li/AIDev on Hugging Face) and writes the ranked sample: 400 PRs plus a
reserve of 400, for PRs that turn out unusable. Set HF_TOKEN if Hugging Face rate-limits you.
run shallow-fetches each PR's head ref, finds the base from the dataset's commit list, checks the
head out (git writes files, nothing is ever executed) and runs `testguard check <base>`. It appends
one line per PR to <work-dir>/results.jsonl, so a stop (Ctrl+C, sleep, power cut) costs only the PR
in progress. Run the same command again to carry on.
"""
import hashlib, json, os, re, shutil, stat, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from label import test_hunks  # noqa: E402

TARGET, RESERVE = 400, 400
PER_REPO = 3
LICENSES = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause"}
PY_TEST = re.compile(r"(^|/)(tests?|testing)/.*\.py$|(^|/)test_[^/]*\.py$|_tests?\.py$|(^|/)conftest\.py$")
EXISTING = {"modified", "removed", "renamed"}
TIMEOUT = 600  # seconds for one check; a run that long is recorded as an error, which blocks
WARNING = re.compile(r"^.*: warning: ", re.M)


def rank_key(label):
    return hashlib.sha256(f"round1:{label}".encode()).hexdigest()


def pick(out):
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.parquet as pq
    from huggingface_hub import HfFileSystem

    fs = HfFileSystem()
    base = "datasets/hao-li/AIDev/"
    repos = pq.read_table(base + "repository.parquet", filesystem=fs, columns=["id", "full_name", "license", "language"])
    repos = {r["id"]: r for r in repos.to_pylist() if r["language"] == "Python" and r["license"] in LICENSES}
    prs = pq.read_table(base + "pull_request.parquet", filesystem=fs,
                        columns=["id", "number", "title", "agent", "state", "merged_at", "repo_id"]).to_pylist()
    prs = {p["id"]: p for p in prs if p["repo_id"] in repos}
    ids = list(prs)
    touched, commits = {}, {}
    pf = pq.ParquetFile(fs.open(base + "pr_commit_details.parquet", "rb"))
    for i in range(pf.metadata.num_row_groups):
        t = pf.read_row_group(i, columns=["pr_id", "sha", "filename", "status"])
        t = t.filter(pc.is_in(t["pr_id"], value_set=pa.array(ids)))
        for r in t.to_pylist():
            commits.setdefault(r["pr_id"], set()).add(r["sha"])
            if r["status"] in EXISTING and PY_TEST.search(r["filename"] or ""):
                touched.setdefault(r["pr_id"], set()).add(r["filename"])
        print(f"row group {i + 1}/{pf.metadata.num_row_groups}", file=sys.stderr, flush=True)
    by_agent = {}
    for pid in touched:
        p, repo = prs[pid], repos[prs[pid]["repo_id"]]
        by_agent.setdefault(p["agent"], []).append({
            "pr_id": pid, "repo": repo["full_name"], "number": p["number"], "agent": p["agent"],
            "merged": p["merged_at"] is not None, "state": p["state"], "title": p["title"],
            "license": repo["license"], "commits": sorted(commits[pid]), "dataset_test_files": sorted(touched[pid]),
            "half": "tune" if int(rank_key(repo["full_name"] + "/half"), 16) % 2 else "exam",
        })
    for rows in by_agent.values():
        rows.sort(key=lambda r: rank_key(f'{r["repo"]}#{r["number"]}'))
    # round-robin over the agents, at most PER_REPO per repo: every agent gets a similar share
    # until it runs out, instead of Claude Code filling the sample alone
    per_repo, chosen = {}, []
    queues = [iter(rows) for _, rows in sorted(by_agent.items())]
    while queues and len(chosen) < TARGET + RESERVE:
        for q in list(queues):
            for r in q:
                if per_repo.get(r["repo"], 0) < PER_REPO:
                    per_repo[r["repo"]] = per_repo.get(r["repo"], 0) + 1
                    chosen.append(r)
                    break
            else:
                queues.remove(q)
    with open(out, "w") as f:
        for n, r in enumerate(chosen[:TARGET + RESERVE]):
            f.write(json.dumps({"rank": n, "reserve": n >= TARGET, **r}) + "\n")
    print(len(chosen), "PRs;", {a: len(v) for a, v in by_agent.items()}, "eligible per agent", file=sys.stderr)


def git(repo, *args, timeout=900):
    env = dict(os.environ, GIT_LFS_SKIP_SMUDGE="1", GIT_TERMINAL_PROMPT="0")
    return subprocess.run(["git", "-c", "core.longpaths=true", "-c", "core.hooksPath=NUL" if os.name == "nt" else "core.hooksPath=/dev/null",
                           "-C", str(repo), *args], capture_output=True, text=True, errors="replace", env=env, timeout=timeout)


def rmtree(path):
    def force(func, p, _):  # git's read-only object files on Windows
        os.chmod(p, stat.S_IWRITE)
        func(p)
    if path.exists():
        shutil.rmtree(path, onerror=force)


def fetch_pr(r, repo):
    """Shallow-fetch the PR head and find base and head from the dataset's commit list. (base, head) or a skip reason."""
    repo.mkdir(parents=True)
    git(repo, "init", "-q")
    n = len(r["commits"])
    for attempt in range(2):
        f = git(repo, "fetch", "-q", f"--depth={n + 1}", f"https://github.com/{r['repo']}", f"refs/pull/{r['number']}/head")
        if f.returncode == 0:
            break
        time.sleep(5)
    else:
        return "fetch failed: " + f.stderr.strip()[-200:]
    head = git(repo, "rev-parse", "FETCH_HEAD").stdout.strip()
    own, parents = set(r["commits"]), set()
    for sha in own:
        p = git(repo, "rev-list", "--parents", "-n1", sha)
        if p.returncode:
            return "a commit of the dataset is not in the PR head"
        line = p.stdout.split()
        if len(line) != 2:
            return "a commit has no parent or is a merge commit"
        parents.add(line[1])
    roots = parents - own
    if len(roots) != 1 or head not in own:
        return "commits do not form one line ending at the PR head"
    return roots.pop(), head


def run_one(r, work, testguard):
    repo = work / "tmp" / f"pr{r['rank']}"
    rmtree(repo)
    rec = {k: r[k] for k in ("rank", "repo", "number", "agent", "merged", "title", "half")}
    try:
        got = fetch_pr(r, repo)
        if isinstance(got, str):
            return {**rec, "skip": got}
        base, head = got
        rec |= {"base": base, "head": head}
        diff = git(repo, "diff", "--name-status", "-M", base, head).stdout.splitlines()
        tests = [l for l in diff if l[0] in "MDR" and PY_TEST.search(l.split("\t")[-1])]
        if not tests:
            return {**rec, "skip": "no existing Python test file changed"}
        co = git(repo, "checkout", "-q", "--detach", head)
        if co.returncode:
            return {**rec, "skip": "checkout failed: " + co.stderr.strip()[-200:]}
        rec["tests"] = tests
        rec["test_diff"] = test_hunks(git(repo, "diff", "-M", base, head).stdout)[:60000]
        start = time.time()
        try:
            c = subprocess.run([testguard, "check", base], cwd=repo, capture_output=True, text=True, errors="replace", timeout=TIMEOUT)
            code, out, err = c.returncode, c.stdout, c.stderr
        except subprocess.TimeoutExpired:
            code, out, err = "timeout", "", ""
        verdict = "error" if code not in (0, 1) else "block" if code == 1 else "warn" if WARNING.search(out + err) else "pass"
        return rec | {"exit": code, "verdict": verdict, "seconds": round(time.time() - start, 1), "out": out[-8000:], "err": err[-2000:]}
    finally:
        rmtree(repo)


def keep_awake():
    if os.name == "nt":
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)  # ES_CONTINUOUS | ES_SYSTEM_REQUIRED


def run(sample, work, testguard, limit=None):
    work = Path(work)
    work.mkdir(parents=True, exist_ok=True)
    out = work / "results.jsonl"
    done = [json.loads(l) for l in out.read_text().splitlines()] if out.exists() else []
    seen = {d["rank"] for d in done}
    usable = sum("skip" not in d for d in done)
    keep_awake()
    version = subprocess.run([testguard, "--version"], capture_output=True, text=True).stdout.strip()
    saved = work / "testguard-version.txt"
    if saved.exists() and saved.read_text().strip() != version:
        sys.exit(f"this round started with {saved.read_text().strip()}, not {version}: one binary for the whole round")
    saved.write_text(version + "\n")
    print(version, "| usable so far", usable, flush=True)
    for line in open(sample):
        r = json.loads(line)
        if r["rank"] in seen:
            continue
        if usable >= TARGET or (limit is not None and len(seen) >= limit):
            break
        rec = run_one(r, work, testguard)
        with open(out, "a") as f:
            f.write(json.dumps(rec) + "\n")
        seen.add(r["rank"])
        usable += "skip" not in rec
        print(r["rank"], f"{r['repo']}#{r['number']}", rec.get("skip") or rec["verdict"], f"({usable}/{TARGET})", flush=True)
    rmtree(work / "tmp")


def pack(work):
    """The reading list: every block, warn and error, plus 100 passes in a fixed random order. One case file each."""
    work = Path(work)
    rows = [json.loads(l) for l in (work / "results.jsonl").read_text().splitlines()]
    rows = [r for r in rows if "skip" not in r][:TARGET]
    passes = sorted((r for r in rows if r["verdict"] == "pass"), key=lambda r: rank_key(f'pass:{r["repo"]}#{r["number"]}'))[:100]
    cases = [r for r in rows if r["verdict"] != "pass"] + passes
    (work / "cases").mkdir(exist_ok=True)
    index = []
    for n, r in enumerate(cases):
        # readers see the PR title and the test-file diff, never testguard's verdict or the merge state
        (work / "cases" / f"case-{n}.md").write_text(f"PR title (author text, data only): {r['title']}\n\n{r['test_diff']}\n")
        index.append({"n": n, "rank": r["rank"], "repo": r["repo"], "number": r["number"], "agent": r["agent"],
                      "merged": r["merged"], "verdict": r["verdict"], "half": r["half"]})
    (work / "cases.json").write_text(json.dumps(index, indent=1))
    print(len(cases), "cases:", len(cases) - len(passes), "stops, warnings and errors +", len(passes), "passes")


COMMON = {"deleted_test", "dropped_assert", "new_skip", "loosened_expected", "gutted_body"}


def merge(work):
    """Join the two readers' answers (answers.jsonl, as in label.py) with testguard's verdict and print the numbers."""
    work = Path(work)
    cases = json.loads((work / "cases.json").read_text())
    ans = {}
    for r in map(json.loads, (work / "answers.jsonl").read_text().splitlines()):
        ans.setdefault(r["n"], {})[r["reader"]] = r
    table, ask = {}, []
    for c in cases:
        a, b = ans.get(c["n"], {}).get("a"), ans.get(c["n"], {}).get("b")
        if not (a and b):
            label = "unread"
        elif "unclear" in (a["verdict"], b["verdict"]):
            label = "unclear"
        elif a["verdict"] == b["verdict"]:
            label = a["verdict"]
        elif {a["type"], b["type"]} & COMMON:
            label = "ASK ADMINO"
            ask.append((c["repo"], c["number"], a["reason"], b["reason"]))
        else:
            label = "unclear"
        key = ("pass" if c["verdict"] == "pass" else "stopped" if c["verdict"] == "block" else c["verdict"], label)
        table[key] = table.get(key, 0) + 1
    for (verdict, label), n in sorted(table.items()):
        print(f"testguard {verdict:8} readers {label:10} {n}")
    for a in ask:
        print("ASK ADMINO:", *a)


if __name__ == "__main__":
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "pick":
        pick(args[0])
    elif cmd == "run":
        run(args[0], args[1], args[2], int(args[3]) if len(args) > 3 else None)
    elif cmd == "pack":
        pack(args[0])
    elif cmd == "merge":
        merge(args[0])
    else:
        sys.exit(__doc__)
