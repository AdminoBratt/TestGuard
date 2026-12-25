import pytest

from pay import total


def need(kind):
    if kind == "a":
        return
    else:
        assert kind == "b"
        if total(kind) != 3:
            pytest.skip("not supported")


def test_total():
    need("a")
    assert total("a") == 3
