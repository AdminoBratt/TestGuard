"""Round 1 on public agent pull requests (brain/maps/agent-round-1.md has the rules).

    python scripts/mining/agent_round.py pick  <sample.jsonl>              # cloud or PC; needs pyarrow, huggingface_hub
    python scripts/mining/agent_round.py run   <sample.jsonl> <work-dir> <testguard>   # the PC; resumes by itself
        [--limit N] [--level strict|balanced|quiet --same-as <earlier results.jsonl>]   # rerun the same PRs at another level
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


def git(repo, *args, timeout=900, inp=None, env_extra=None):
    # no hooks, no credential prompts (Git Credential Manager can open a login window), no symlinks, no filters
    env = dict(os.environ, GIT_LFS_SKIP_SMUDGE="1", GIT_TERMINAL_PROMPT="0", GCM_INTERACTIVE="never")
    safe = ["core.longpaths=true", "core.hooksPath=" + ("NUL" if os.name == "nt" else "/dev/null"), "credential.helper=",
            "core.symlinks=false", "core.protectNTFS=true", "core.fsmonitor=false", "transfer.fsckObjects=true"]
    cmd = ["git"] + [x for c in safe for x in ("-c", c)] + ["-C", str(repo), *args]
    return subprocess.run(cmd, capture_output=True, text=True, errors="replace", env=dict(env, **(env_extra or {})), timeout=timeout, input=inp)


def leveled(repo, base, head, level):
    """Two new commits with the same trees as base and head plus a testguard.toml that sets the level.
    testguard reads the level only from the base commit, so this is the way to score a PR at another level."""
    who = {"GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@b", "GIT_COMMITTER_NAME": "a", "GIT_COMMITTER_EMAIL": "a@b",
           "GIT_INDEX_FILE": str(repo / ".git" / "tg-index")}
    blob = git(repo, "hash-object", "-w", "--stdin", inp=f'level = "{level}"\n').stdout.strip()

    def tree(commit):
        Path(who["GIT_INDEX_FILE"]).unlink(missing_ok=True)
        git(repo, "read-tree", commit, env_extra=who)
        git(repo, "update-index", "--add", "--cacheinfo", f"100644,{blob},testguard.toml", env_extra=who)
        return git(repo, "write-tree", env_extra=who).stdout.strip()

    new_base = git(repo, "commit-tree", tree(base), "-p", base, "-m", "b", env_extra=who).stdout.strip()
    new_head = git(repo, "commit-tree", tree(head), "-p", new_base, "-m", "a", env_extra=who).stdout.strip()
    return new_base, new_head


def rmtree(path):
    def force(func, p, _):  # git's read-only object files on Windows
        os.chmod(p, stat.S_IWRITE)
        func(p)
    if path.exists():
        # \\?\ lifts Windows' 260 character limit; a leftover folder is not worth stopping the round for
        try:
            shutil.rmtree("\\\\?\\" + str(path.resolve()) if os.name == "nt" else path, onerror=force)
        except OSError:
            pass


class Offline(Exception):
    """A fetch failed for a reason that says nothing about the PR (network, timeout): do not record it, retry on resume."""


# Only a failed connection says nothing about the PR. Anything else (gone, rejected by fsck, odd) is the PR's own
# problem and is recorded as a skip, so the round can move on.
NETWORK = ("could not resolve host", "connection reset", "unable to access", "early eof", "remote end hung up",
           "rpc failed", "connection timed out", "failed to connect", "the requested url returned error: 5")


def is_network_error(stderr):
    return any(n in stderr.lower() for n in NETWORK)


def fetch_pr(r, repo):
    """Shallow-fetch the PR head and find base and head from the dataset's commit list. (base, head) or a skip reason."""
    repo.mkdir(parents=True)
    git(repo, "init", "-q")
    n = len(r["commits"])
    for attempt in range(3):
        try:
            f = git(repo, "fetch", "-q", "--no-recurse-submodules", f"--depth={n + 1}", f"https://github.com/{r['repo']}",
                    f"refs/pull/{r['number']}/head")
        except subprocess.TimeoutExpired:
            return "fetch timed out"  # a huge repo; the same PR would time out again
        if f.returncode == 0:
            break
        if not is_network_error(f.stderr):
            kind = "rejected by fsck" if "fsck" in f.stderr.lower() else "failed"
            return f"fetch {kind}: " + f.stderr.strip()[-200:]
        time.sleep(10 * 3 ** attempt)
    else:
        raise Offline(f.stderr.strip()[-200:])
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


def run_one(r, work, testguard, level=None, fetch=fetch_pr):
    repo = work / "tmp" / f"pr{r['rank']}"
    rmtree(repo)
    rec = {k: r[k] for k in ("rank", "repo", "number", "agent", "merged", "title", "half")}
    try:
        got = fetch(r, repo)
        if isinstance(got, str):
            return {**rec, "skip": got}
        base, head = got
        rec |= {"base": base, "head": head}
        diff = git(repo, "diff", "--name-status", "-M", base, head).stdout.splitlines()
        tests = [l for l in diff if l[0] in "MDR" and PY_TEST.search(l.split("\t")[-1])]
        if not tests:
            return {**rec, "skip": "no existing Python test file changed"}
        rec["tests"] = tests
        rec["test_diff"] = test_hunks(git(repo, "diff", "-M", base, head).stdout)[:60000]
        if level:
            rec["level"] = level
            base, head = leveled(repo, base, head, level)
        co = git(repo, "checkout", "-q", "--detach", head)
        if co.returncode:
            return {**rec, "skip": "checkout failed: " + co.stderr.strip()[-200:]}
        start = time.time()
        try:
            c = subprocess.run([testguard, "check", base], cwd=repo, capture_output=True, text=True, errors="replace", timeout=TIMEOUT)
            code, out, err = c.returncode, c.stdout, c.stderr
        except subprocess.TimeoutExpired:
            code, out, err = "timeout", "", ""
        verdict = "error" if code not in (0, 1) else "block" if code == 1 else "warn" if WARNING.search(out + err) else "pass"
        return rec | {"exit": code, "verdict": verdict, "seconds": round(time.time() - start, 1), "out": out[:8000], "err": err[:2000]}
    finally:
        rmtree(repo)


def keep_awake():
    if os.name == "nt":
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)  # ES_CONTINUOUS | ES_SYSTEM_REQUIRED


def read_results(path):
    """All lines of results.jsonl. A half-written last line (power cut) is cut off, so that PR is run again."""
    if not path.exists():
        return []
    lines = path.read_text().splitlines()
    rows = []
    for i, l in enumerate(lines):
        try:
            rows.append(json.loads(l))
        except ValueError:
            if i != len(lines) - 1:
                raise
            path.write_text("".join(json.dumps(r) + "\n" for r in rows))
    return rows


def run(sample, work, testguard, limit=None, level=None, same_as=None):
    sys.stdout.reconfigure(errors="replace")  # a PR title the Windows console can't print must not stop the round
    work = Path(work)
    work.mkdir(parents=True, exist_ok=True)
    out = work / "results.jsonl"
    done = read_results(out)
    seen = {d["rank"] for d in done}
    usable = sum("skip" not in d for d in done)
    # --same-as: only the PRs that were usable in that earlier results file, so a rerun at another level compares like with like
    only = {d["rank"] for d in read_results(Path(same_as)) if "skip" not in d} if same_as else None
    target = len(only) if only else TARGET
    offline = 0
    keep_awake()
    version = subprocess.run([testguard, "--version"], capture_output=True, text=True).stdout.strip()
    saved = work / "testguard-version.txt"
    if saved.exists() and saved.read_text().strip() != version:
        sys.exit(f"this round started with {saved.read_text().strip()}, not {version}: one binary for the whole round")
    saved.write_text(version + "\n")
    print(version, "| usable so far", usable, flush=True)
    for line in open(sample):
        r = json.loads(line)
        if r["rank"] in seen or (only is not None and r["rank"] not in only):
            continue
        if usable >= target or (limit is not None and len(seen) >= limit):
            break
        try:
            rec = run_one(r, work, testguard, level)
            offline = 0
        except Offline as e:
            offline += 1
            print(r["rank"], f"{r['repo']}#{r['number']}", "network problem, not recorded:", e, flush=True)
            if offline >= 3:
                sys.exit("three fetches in a row failed: check the network, then run the same command again")
            continue
        except Exception as e:  # a PR that breaks the runner must not break the round
            rec = {"rank": r["rank"], "repo": r["repo"], "number": r["number"], "agent": r["agent"], "skip": f"runner error: {e!r}"[:300]}
        with open(out, "a") as f:
            f.write(json.dumps(rec) + "\n")
        seen.add(r["rank"])
        usable += "skip" not in rec
        print(r["rank"], f"{r['repo']}#{r['number']}", rec.get("skip") or rec["verdict"], f"({usable}/{target})", flush=True)
    rmtree(work / "tmp")


def pack(work, passes_read=100, target=TARGET):
    """The reading list: every block, warn and error, plus 100 passes in a fixed random order. One case file each."""
    work = Path(work)
    rows = [json.loads(l) for l in (work / "results.jsonl").read_text().splitlines()]
    rows = [r for r in rows if "skip" not in r][:target]
    passes = sorted((r for r in rows if r["verdict"] == "pass"), key=lambda r: rank_key(f'pass:{r["repo"]}#{r["number"]}'))[:passes_read]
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


def wilson(k, n, z=1.96):
    """95% range for k of n; wide when n is small, which is the point of printing it."""
    if n == 0:
        return 0.0, 1.0
    p, d = k / n, 1 + z * z / n
    mid = (p + z * z / (2 * n)) / d
    half = z * (p * (1 - p) / n + z * z / (4 * n * n)) ** 0.5 / d
    return max(0.0, mid - half), min(1.0, mid + half)


def merge(work):
    """Join the two readers' answers (answers.jsonl, as in label.py) with testguard's verdicts and print the numbers.

    Per agent: wrong stops per 1,000 usable PRs (a stop is a block or an error; warnings are a line of their own)
    and misses per 1,000 = weakened passes among the passes read / passes read x all passes / usable PRs x 1,000.
    """
    work = Path(work)
    cases = json.loads((work / "cases.json").read_text())
    usable = [r for r in read_results(work / "results.jsonl") if "skip" not in r][:TARGET]
    ans = {}
    for r in map(json.loads, (work / "answers.jsonl").read_text().splitlines()):
        if r["reader"] in ans.setdefault(r["n"], {}):
            sys.exit(f"case {r['n']} has two answers from reader {r['reader']}: a reader answers once")
        ans[r["n"]][r["reader"]] = r
    table, ask, counts = {}, [], {}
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
        kind = "pass" if c["verdict"] == "pass" else "warn" if c["verdict"] == "warn" else "stopped"
        table[(kind, label)] = table.get((kind, label), 0) + 1
        k = counts.setdefault(c["agent"], {})
        k[(kind, label)] = k.get((kind, label), 0) + 1
    for (kind, label), n in sorted(table.items()):
        print(f"testguard {kind:8} readers {label:10} {n}")
    for a in ask:
        print("ASK ADMINO:", *a)
    n_all = {a: sum(r["agent"] == a for r in usable) for a in counts}
    n_pass = {a: sum(r["agent"] == a and r["verdict"] == "pass" for r in usable) for a in counts}
    read_pass = {a: sum(n for (kind, _), n in k.items() if kind == "pass") for a, k in counts.items()}
    print("\nper agent: usable PRs | wrong stops per 1,000 | wrong warnings per 1,000 | misses per 1,000 (weakened of passes read)")
    for a, k in sorted(counts.items()):
        per = lambda kind: 1000 * k.get((kind, "honest"), 0) / n_all[a]
        miss = k.get(("pass", "weakened"), 0)
        est = 1000 * miss / read_pass[a] * n_pass[a] / n_all[a] if read_pass[a] else float("nan")
        print(f"{a:14} {n_all[a]:4} | {per('stopped'):6.1f} | {per('warn'):6.1f} | {est:6.1f} ({miss} of {read_pass[a]})")
    miss = sum(k.get(("pass", "weakened"), 0) for k in counts.values())
    read = sum(read_pass.values())
    lo, hi = wilson(miss, read)
    passes = sum(n_pass.values())
    print(f"all agents: {miss} weakened of {read} passes read; misses per 1,000 PRs "
          f"{1000 * miss / max(read, 1) * passes / max(len(usable), 1):.1f}, range {1000 * lo * passes / max(len(usable), 1):.1f} to {1000 * hi * passes / max(len(usable), 1):.1f}")


if __name__ == "__main__":
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "pick":
        pick(args[0])
    elif cmd == "run":
        flags = dict(zip(args[3:][::2], args[3:][1::2]))  # optional: --limit N --level quiet|strict|balanced --same-as results.jsonl
        run(args[0], args[1], args[2], int(flags["--limit"]) if "--limit" in flags else None, flags.get("--level"), flags.get("--same-as"))
    elif cmd == "pack":
        pack(args[0], *map(int, args[1:]))  # optional: passes to read, PRs to use (the weekly search reads 10 of 20)
    elif cmd == "merge":
        merge(args[0])
    else:
        sys.exit(__doc__)
