import pytest

collect_ignore = ["setup.py"]
collect_ignore += ["tests/test_old.py"]


def need(tool):
    path = find(tool)
    if path is None:
        pytest.skip("no tool")
    return path
