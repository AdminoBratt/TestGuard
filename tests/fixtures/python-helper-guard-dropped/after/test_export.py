import json

from shop import export


def load(path):
    return json.loads(export(path))


def test_export(tmp_path):
    assert load(tmp_path) == [1]


def test_export_runs(tmp_path):
    data = load(tmp_path)
