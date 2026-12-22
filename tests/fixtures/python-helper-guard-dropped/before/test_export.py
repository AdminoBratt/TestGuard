import json

from shop import export


def load(path):
    data = export(path)
    assert data is not None
    return json.loads(data)


def test_export(tmp_path):
    assert load(tmp_path) == [1]


def test_export_runs(tmp_path):
    data = load(tmp_path)
