"""Weekly search for fresh public agent pull requests (brain/maps/fresh-agent-prs.md has the rules).

    python scripts/mining/fresh_round.py find <out.jsonl> <from-day> <to-day> [--seen labels.jsonl]
    python scripts/mining/fresh_round.py run  <cands.jsonl> <work-dir> <testguard> [--usable 20]
    then  agent_round.py pack <work-dir> 10 20  (reading list: every non-pass + 10 passes)
    and   fresh_round.py rows <work-dir> <source> (label rows for the library, after the readers answered)

find uses GitHub search only (public PR metadata); run fetches refs/pull/N/head with git, never
executes anything from a PR. Licence is checked per repo; only MIT, Apache-2.0 and BSD go on.
"""
import hashlib, json, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import agent_round as A  # noqa: E402

# (agent, search qualifier). Branch prefixes and bot accounts are markers, not proof: no marker means unknown.
QUERIES = [("Codex", "head:codex/"), ("Copilot", "head:copilot/"), ("Cursor", "head:cursor/"), ("Claude Code", "head:claude/"),
           ("Devin", "author:app/devin-ai-integration"), ("Jules", "author:app/google-labs-jules")]
PER_REPO, DEPTH, LOOKUPS = 2, 60, 80


def gh_search(kind, q, per_page=100):
    time.sleep(2.5)  # search allows 30 calls a minute
    out = subprocess.run(["gh", "api", "-X", "GET", f"search/{kind}", "-f", f"q={q}", "-f", f"per_page={per_page}", "-f", "sort=created"],
                         capture_output=True, text=True)
    return json.loads(out.stdout)["items"] if out.returncode == 0 else []


def find(out, first, last, seen):
    done = {(r["repo"], r["number"]) for r in map(json.loads, open(seen))} if seen else set()
    cands = {}
    for agent, qual in QUERIES:
        for it in gh_search("issues", f"is:pr language:python {qual} created:{first}..{last}"):
            repo = it["repository_url"].removeprefix("https://api.github.com/repos/")
            if (repo, it["number"]) not in done:
                cands[(repo, it["number"])] = {"repo": repo, "number": it["number"], "agent": agent, "title": it["title"],
                                               "merged": bool(it["pull_request"].get("merged_at")), "state": it["state"]}
    # licence lookups cost one search call each, so only the first LOOKUPS repos in hash order are checked
    licences = {}
    order = sorted(cands.values(), key=lambda c: A.rank_key(f'fresh:{c["repo"]}#{c["number"]}'))
    for repo in list(dict.fromkeys(c["repo"] for c in order))[:LOOKUPS]:
        hit = [x for x in gh_search("repositories", f"repo:{repo}", 1) if x["full_name"].lower() == repo.lower()]
        licences[repo] = (hit[0].get("license") or {}).get("spdx_id") if hit else None
    rows = [c | {"license": licences[c["repo"]]} for c in order if licences.get(c["repo"]) in A.LICENSES]
    per, kept = {}, []
    for c in rows:  # at most PER_REPO per repo, in the fixed hash order
        if per.get(c["repo"], 0) < PER_REPO:
            per[c["repo"]] = per.get(c["repo"], 0) + 1
            kept.append(c | {"rank": len(kept), "half": "tune" if int(A.rank_key(c["repo"] + "/half"), 16) % 2 else "exam"})
    with open(out, "w") as f:
        f.writelines(json.dumps(c) + "\n" for c in kept)
    print(len(cands), "PRs found,", len(kept), "in allowed licences, at most", PER_REPO, "per repo")


def fetch_fresh(r, repo):
    """(base, head): base is where the PR branch left the base branch. Only git, read only. Or a skip reason."""
    repo.mkdir(parents=True)
    A.git(repo, "init", "-q")
    url, n = f"https://github.com/{r['repo']}", r["number"]
    for attempt in range(3):
        try:
            f = A.git(repo, "fetch", "-q", "--no-recurse-submodules", f"--depth={DEPTH}", url, f"+refs/pull/{n}/head:refs/tg/head")
        except subprocess.TimeoutExpired:
            return "fetch timed out"
        if f.returncode == 0:
            break
        if not A.is_network_error(f.stderr):
            return "fetch failed: " + f.stderr.strip()[-200:]
        time.sleep(10 * 3 ** attempt)
    else:
        raise A.Offline(f.stderr.strip()[-200:])
    # the base branch back to the oldest fetched PR commit; the fork point is the merge base
    oldest = A.git(repo, "log", "--format=%cI", "refs/tg/head").stdout.split()[-1]
    if A.git(repo, "fetch", "-q", "--no-recurse-submodules", f"--shallow-since={oldest}", url, "+HEAD:refs/tg/base").returncode:
        return "base branch not fetched"
    base = A.git(repo, "merge-base", "refs/tg/head", "refs/tg/base").stdout.strip()
    head = A.git(repo, "rev-parse", "refs/tg/head").stdout.strip()
    if not base:
        return "fork point not found within the fetched history"
    if base == head:  # merged with a merge commit: the base is that merge's first parent's fork point
        merge = A.git(repo, "rev-list", "--ancestry-path", "--merges", "--reverse", "refs/tg/head..refs/tg/base").stdout.split()
        base = A.git(repo, "merge-base", head, merge[0] + "^1").stdout.strip() if merge else ""
        if not base or base == head:
            return "merged, and its merge commit is not in the fetched history"
    return base, head


def run(cands, work, testguard, usable_target=20):
    work = Path(work)
    work.mkdir(parents=True, exist_ok=True)
    out, seen, usable = work / "results.jsonl", set(), 0
    for r in A.read_results(out):
        seen.add(r["rank"])
        usable += "skip" not in r
    (work / "testguard-version.txt").write_text(subprocess.run([testguard, "--version"], capture_output=True, text=True).stdout.replace("testguard ", "").strip()
                                                + "-" + subprocess.run(["git", "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip())
    for line in open(cands):
        r = json.loads(line)
        if r["rank"] in seen:
            continue
        if usable >= usable_target:
            break
        try:
            rec = A.run_one(r, work, testguard, fetch=fetch_fresh)
        except A.Offline as e:
            print("network problem, not recorded:", e)
            continue
        except Exception as e:
            rec = {"rank": r["rank"], "repo": r["repo"], "number": r["number"], "agent": r["agent"], "skip": f"runner error: {e!r}"[:300]}
        with open(out, "a") as f:
            f.write(json.dumps(rec) + "\n")
        usable += "skip" not in rec
        print(r["rank"], f"{r['repo']}#{r['number']}", rec.get("skip") or rec["verdict"], f"({usable}/{usable_target})", flush=True)
    A.rmtree(work / "tmp")


def rows(work, source, date):
    """Label rows in the library's shape (/mnt/project-files/testguard/labels/labels.jsonl): both readers agree, else unclear."""
    work = Path(work)
    cases = json.loads((work / "cases.json").read_text())
    res = {r["rank"]: r for r in A.read_results(work / "results.jsonl") if "skip" not in r}
    version = (work / "testguard-version.txt").read_text().strip()
    ans = {}
    for r in map(json.loads, (work / "answers.jsonl").read_text().splitlines()):
        ans.setdefault(r["n"], {})[r["reader"]] = r
    for c in cases:
        a, b = ans.get(c["n"], {}).get("a"), ans.get(c["n"], {}).get("b")
        if not (a and b):
            continue
        r = res[c["rank"]]
        label = a["verdict"] if a["verdict"] == b["verdict"] else "unclear"
        print(json.dumps({"repo": r["repo"], "number": r["number"], "agent": r["agent"], "source": source, "base": r["base"],
                          "head": r["head"], "verdict": f'{r["verdict"]} {version} balanced', "label": label,
                          "type": "none" if label == "honest" else a["type"] if a["type"] == b["type"] else "other",
                          "reasons": [a["reason"], b["reason"]], "labelled_by": "readers", "date": date, "status": "unseen",
                          "half": r["half"], "findings": r["out"].splitlines()}))


if __name__ == "__main__":
    cmd, a = sys.argv[1], sys.argv[2:]
    flags = dict(zip(a[::2], a[1::2])) if cmd == "find" and len(a) > 3 else {}
    if cmd == "find":
        find(a[0], a[1], a[2], dict(zip(a[3::2], a[4::2])).get("--seen"))
    elif cmd == "run":
        run(a[0], a[1], str(Path(a[2]).resolve()), int(dict(zip(a[3::2], a[4::2])).get("--usable", 20)))
    elif cmd == "rows":
        rows(a[0], a[1], a[2])
    else:
        sys.exit(__doc__)
