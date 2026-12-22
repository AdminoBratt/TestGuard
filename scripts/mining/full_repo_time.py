"""Time `testguard check <commit>^` on full checkouts of public Python repos, and census each repo.

    python scripts/mining/full_repo_time.py <testguard-bin> <workdir> <out.jsonl> <owner/name>...
    options (before the repos): --commits N (default 5), --limit S (default 120), --depth D

Per repo: a shallow clone (network, never part of testguard), a census of the tip checkout (Python
files, test files, bytes, files that are not UTF-8, files `ast.parse` rejects, symlinks,
notebooks, generated files), then the newest N first-parent commits that touch a .py file are
checked out one by one and checked, one at a time (so the timings don't fight over the CPU).
Each row records seconds, user and system CPU, peak memory, exit code, the last of stderr, and
the commit's size. Repos are untrusted: files are read and parsed with `ast`, never imported
or run. PATH gets /usr/bin first: the container's git wrapper is about 10 times slower.
"""
import ast, json, os, subprocess, sys, time

ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"])
TEST = ("test_", "_test.py", "conftest.py")


def git(repo, *a, check=True):
    r = subprocess.run(["git", "-C", repo, *a], env=ENV, capture_output=True)
    if check and r.returncode:
        raise RuntimeError(f"git {a[0]}: {r.stderr.decode(errors='replace')[:200]}")
    return r.stdout.decode(errors="replace")


def census(repo):
    """Facts about the tip checkout that could predict or explain a slow or failed run."""
    c = dict(py=0, tests=0, py_bytes=0, non_utf8=0, syntax_err=0, symlinks=0, notebooks=0,
             generated=0, biggest=0, biggest_file="", errs=[])
    for root, dirs, files in os.walk(repo):
        dirs[:] = [d for d in dirs if d != ".git"]
        for f in files:
            p = os.path.join(root, f)
            if f.endswith(".ipynb"):
                c["notebooks"] += 1
            if not f.endswith(".py"):
                continue
            if os.path.islink(p):
                c["symlinks"] += 1
                continue
            c["py"] += 1
            c["tests"] += f.startswith(TEST[0]) or f.endswith(TEST[1]) or f == TEST[2]
            raw = open(p, "rb").read()
            c["py_bytes"] += len(raw)
            if len(raw) > c["biggest"]:
                c["biggest"], c["biggest_file"] = len(raw), os.path.relpath(p, repo)
            try:
                src = raw.decode("utf-8")
            except UnicodeDecodeError:
                c["non_utf8"] += 1
                continue
            if "generated" in src[:300].lower():
                c["generated"] += 1
            try:
                ast.parse(src)
            except (SyntaxError, ValueError, RecursionError, MemoryError) as e:
                c["syntax_err"] += 1
                if len(c["errs"]) < 8:
                    c["errs"].append(f"{os.path.relpath(p, repo)}: {type(e).__name__}")
    return c


def timed(cmd, cwd, limit):
    """Run cmd; seconds, CPU and peak memory of this child alone (wait4), output kept in temp files."""
    import tempfile
    start = time.time()
    with tempfile.TemporaryFile() as o, tempfile.TemporaryFile() as e:
        p = subprocess.Popen(cmd, cwd=cwd, env=ENV, stdout=o, stderr=e)
        while True:
            pid, status, ru = os.wait4(p.pid, os.WNOHANG)
            if pid:
                break
            if time.time() - start > limit:
                p.kill(); os.wait4(p.pid, 0)
                return dict(timeout=limit, secs=round(time.time() - start, 2))
            time.sleep(0.01)
        secs = time.time() - start
        o.seek(0); e.seek(0)
        out, err = o.read(), e.read()
    return dict(secs=round(secs, 3), cpu=round(ru.ru_utime + ru.ru_stime, 3), exit=os.waitstatus_to_exitcode(status),
                out_lines=out.count(b"\n"), out=out.decode(errors="replace")[-600:], err=err.decode(errors="replace")[-400:],
                rss_mb=ru.ru_maxrss // 1024)


def main():
    args = sys.argv[1:]
    n, limit, depth = 5, 120, None
    while args[0].startswith("--"):
        k, v = args[0], args[1]; args = args[2:]
        n, limit, depth = (int(v) if k == "--commits" else n), (int(v) if k == "--limit" else limit), (int(v) if k == "--depth" else depth)
    tg, work, out = os.path.abspath(args[0]), os.path.abspath(args[1]), args[2]
    depth = depth or n * 6 + 3
    os.makedirs(work, exist_ok=True)
    for name in args[3:]:
        repo = os.path.join(work, name.replace("/", "_"))
        if not os.path.isdir(repo):
            subprocess.run(["git", "clone", "-q", "--depth", str(depth), f"https://github.com/{name}", repo], env=ENV, check=True)
        git(repo, "reset", "-q", "--hard"); git(repo, "clean", "-qfdx")
        c = census(repo)
        picked = []
        for sha in git(repo, "rev-list", "--first-parent", "-n", str(depth), "HEAD").split():
            if len(picked) == n:
                break
            if subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", f"{sha}^"], env=ENV, capture_output=True).returncode:
                continue  # the shallow boundary has no parent
            files = git(repo, "diff", "--name-only", f"{sha}^", sha).split("\n")
            py = [f for f in files if f.endswith(".py")]
            if py:
                picked.append((sha, len(files) - 1, len(py), sum(f.split("/")[-1].startswith("test_") or "/tests/" in f or f.startswith("tests/") for f in py)))
        for sha, nfiles, npy, ntest in picked:
            git(repo, "checkout", "-q", "-f", sha)
            row = dict(repo=name, sha=sha, files=nfiles, py_files=npy, test_files=ntest, **{k: v for k, v in c.items() if k != "errs"}, errs=c["errs"])
            row.update(timed([tg, "check", f"{sha}^"], repo, limit))
            with open(out, "a") as f:
                f.write(json.dumps(row) + "\n")
            print(name, sha[:8], row.get("secs"), row.get("exit"), c["py"], flush=True)


if __name__ == "__main__":
    main()
