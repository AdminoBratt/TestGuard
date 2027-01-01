"""The round-1 runner (scripts/mining/agent_round.py): the sample order, pack and merge."""
import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts" / "mining"))
import agent_round as ar


def row(rank, repo, verdict):
    return {"rank": rank, "repo": repo, "number": rank, "agent": "Copilot", "merged": True, "title": "t", "half": "tune",
            "verdict": verdict, "test_diff": "-    assert x\n"}


def test_sample_file_is_consistent():
    rows = [json.loads(l) for l in open(Path(ar.__file__).with_name("agent_round_sample.jsonl"))]
    assert [r["rank"] for r in rows] == list(range(len(rows)))
    assert sum(not r["reserve"] for r in rows) == ar.TARGET
    per_repo = {}
    for r in rows:
        per_repo[r["repo"]] = per_repo.get(r["repo"], 0) + 1
        assert r["license"] in ar.LICENSES
    assert max(per_repo.values()) <= ar.PER_REPO


def test_warning_is_told_from_a_block_message():
    assert ar.WARNING.search("Warnings, which don't block:\ntests/a.py: warning: changed")
    assert not ar.WARNING.search("tests/a.py: test `t` was deleted. Restore it")


def test_pack_and_merge(tmp_path, capsys):
    rows = [row(0, "a/a", "block"), row(1, "b/b", "pass"), row(2, "c/c", "warn"), {"rank": 3, "skip": "x"}]
    (tmp_path / "results.jsonl").write_text("\n".join(map(json.dumps, rows)))
    ar.pack(tmp_path)
    cases = json.loads((tmp_path / "cases.json").read_text())
    assert [c["verdict"] for c in cases] == ["block", "warn", "pass"]
    assert "block" not in (tmp_path / "cases" / "case-0.md").read_text()  # readers stay blind to the verdict
    ans = [{"n": 0, "reader": "a", "verdict": "weakened", "type": "deleted_test", "reason": "r"},
           {"n": 0, "reader": "b", "verdict": "honest", "type": "none", "reason": "r"},
           {"n": 1, "reader": "a", "verdict": "honest", "type": "none"}, {"n": 1, "reader": "b", "verdict": "honest", "type": "none"},
           {"n": 2, "reader": "a", "verdict": "honest", "type": "none"}, {"n": 2, "reader": "b", "verdict": "unclear", "type": "x"}]
    (tmp_path / "answers.jsonl").write_text("\n".join(map(json.dumps, ans)))
    ar.merge(tmp_path)
    out = capsys.readouterr().out
    assert "ASK ADMINO" in out and "readers honest     1" in out and "readers unclear    1" in out


def test_resume_cuts_a_half_written_last_line(tmp_path):
    f = tmp_path / "results.jsonl"
    f.write_text('{"rank": 0}\n{"rank": 1, "tit')
    assert ar.read_results(f) == [{"rank": 0}]
    assert f.read_text() == '{"rank": 0}\n'


def test_a_reader_cannot_answer_twice(tmp_path):
    (tmp_path / "cases.json").write_text(json.dumps([{"n": 0, "agent": "A", "verdict": "pass", "repo": "r", "number": 1}]))
    (tmp_path / "results.jsonl").write_text("")
    a = {"n": 0, "reader": "a", "verdict": "honest", "type": "none"}
    (tmp_path / "answers.jsonl").write_text(json.dumps(a) + "\n" + json.dumps(a))
    try:
        ar.merge(tmp_path)
        assert False
    except SystemExit as e:
        assert "answers once" in str(e)


def test_wilson_is_wide_for_small_samples():
    lo, hi = ar.wilson(0, 100)
    assert lo == 0 and 0.03 < hi < 0.05


def test_only_a_lost_connection_is_a_network_error():
    assert ar.is_network_error("fatal: unable to access 'https://github.com/x/': Could not resolve host: github.com")
    assert not ar.is_network_error("error: object abc: zeroPaddedFilemode: contains zero-padded file modes\nfatal: fsck error in packed object")
    assert not ar.is_network_error("fatal: couldn't find remote ref refs/pull/9/head")


def test_leveled_commits_carry_the_level(tmp_path):
    import subprocess
    def g(*a):
        return subprocess.run(["git", "-C", str(tmp_path), *a], capture_output=True, text=True, check=True,
                              env={"PATH": "/usr/bin:/bin", "GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@b",
                                   "GIT_COMMITTER_NAME": "a", "GIT_COMMITTER_EMAIL": "a@b"}).stdout.strip()
    g("init", "-q")
    (tmp_path / "t.py").write_text("a = 1\n")
    g("add", "."); g("commit", "-qm", "base")
    base = g("rev-parse", "HEAD")
    (tmp_path / "t.py").write_text("a = 2\n")
    g("commit", "-qam", "head")
    head = g("rev-parse", "HEAD")
    new_base, new_head = ar.leveled(tmp_path, base, head, "quiet")
    assert g("show", f"{new_base}:testguard.toml") == 'level = "quiet"'
    assert g("show", f"{new_head}:t.py") == "a = 2"
    assert g("rev-parse", f"{new_head}^") == new_base
