import sys

import pytest


def test_total():
    pytest.skip("later")
    assert total([1, 2]) == 3


@pytest.mark.parametrize("n", [1, 2])
def test_link(n):
    link("a", n)
    assert read("a") == n


def try_link(name, n):
    try:
        link(name, n)
    except OSError:
        pytest.skip("no links here")
