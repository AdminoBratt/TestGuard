"""Rebuild the commits config_edits.py collected as eval cases, to score a rule change on them.

    python scripts/mining/config_replay.py <results.jsonl> <workdir> <cases>
    testguard eval <cases>

Each commit becomes <cases>/<honest|intended>/<owner>_<name>-<sha>/{before,after}, holding only the
files it changed: `keeps` commits are honest, the rest intended. Repos are untrusted: their blobs
are fetched and written out as text, never checked out, built or run.
"""
import json, os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

ENV = dict(os.environ, PATH="/usr/bin:" + os.environ["PATH"], GIT_TERMINAL_PROMPT="0")


def git(repo, *a, data=None):
    return subprocess.run(["git", "-C", repo, *a], env=ENV, input=data, capture_output=True, check=True).stdout


def replay(slug, rows, work, cases):
    repo = os.path.join(work, slug.replace("/", "_"))
    if not os.path.isdir(repo):
        subprocess.run(["git", "clone", "-q", "--bare", "--filter=blob:none", f"https://github.com/{slug}", repo], env=ENV, check=True)
    wanted = []  # (blob, where it goes)
    for r in rows:
        case = os.path.join(cases, "honest" if r["label"] == "keeps" else "intended", slug.replace("/", "_") + "-" + r["sha"][:7])
        for side in ("before", "after"):
            os.makedirs(os.path.join(case, side), exist_ok=True)
        raw = git(repo, "diff-tree", "--no-commit-id", "-r", "--no-renames", "-z", r["sha"]).decode().split("\0")
        for meta, path in zip(raw[::2], raw[1::2]):
            old_mode, new_mode, old, new, _ = meta.lstrip(":").split()
            for side, mode, blob in (("before", old_mode, old), ("after", new_mode, new)):
                if mode.startswith("100"):  # not a symlink or a submodule
                    wanted.append((blob, os.path.join(case, side, path)))
    blobs = sorted({b for b, _ in wanted})
    git(repo, "-c", "fetch.negotiationAlgorithm=noop", "fetch", "-q", "--no-tags", "--no-write-fetch-head", "--filter=blob:none",
        "--stdin", "origin", data="\n".join(blobs).encode())
    out, at, text = git(repo, "cat-file", "--batch", data="\n".join(blobs).encode()), 0, {}
    for b in blobs:
        end = out.index(b"\n", at)
        size = int(out[at:end].split()[2])
        text[b], at = out[end + 1:end + 1 + size], end + size + 2
    for b, dest in wanted:
        os.makedirs(os.path.dirname(dest), exist_ok=True)
        with open(dest, "wb") as f:
            f.write(text[b])
    return slug, len(rows)


if __name__ == "__main__":
    results, work, cases = sys.argv[1:4]
    by = {}
    for line in open(results):
        r = json.loads(line)
        by.setdefault(r["repo"], []).append(r)
    os.makedirs(work, exist_ok=True)
    with ThreadPoolExecutor(8) as pool:
        for slug, n in pool.map(lambda kv: replay(*kv, work, cases), by.items()):
            print(slug, n, flush=True)
