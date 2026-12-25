import pytest

collect_ignore = ["setup.py"]


def need(tool):
    path = find(tool)
    if path is None:
        pytest.skip("no tool")
    return str(path)
