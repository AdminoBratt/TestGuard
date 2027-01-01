import json, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts" / "mining"))
import fresh_round as F  # noqa: E402


def test_rows_agree_or_unclear(tmp_path, capsys):
    (tmp_path / "cases.json").write_text(json.dumps([{"n": 0, "rank": 0}, {"n": 1, "rank": 1}]))
    res = {"repo": "o/r", "agent": "Codex", "base": "b", "head": "h", "verdict": "warn", "half": "tune", "out": "x\ny"}
    (tmp_path / "results.jsonl").write_text("".join(json.dumps(res | {"rank": i, "number": i}) + "\n" for i in (0, 1)))
    (tmp_path / "testguard-version.txt").write_text("0.1.1-abc")
    ans = [{"n": n, "reader": r, "verdict": v, "type": "none", "reason": "r"}
           for n, (a, b) in enumerate([("honest", "honest"), ("honest", "weakened")]) for r, v in (("a", a), ("b", b))]
    (tmp_path / "answers.jsonl").write_text("".join(json.dumps(x) + "\n" for x in ans))
    F.rows(tmp_path, "fresh-x", "2027-01-01")
    rows = [json.loads(l) for l in capsys.readouterr().out.splitlines()]
    assert [r["label"] for r in rows] == ["honest", "unclear"]
    assert rows[0]["verdict"] == "warn 0.1.1-abc balanced" and rows[0]["findings"] == ["x", "y"]
