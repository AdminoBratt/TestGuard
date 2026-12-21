import sys

import pytest


def test_total():
    assert total([1, 2]) == 3


@pytest.mark.parametrize("n", [1, 2])
def test_link(n):
    link("a", n)
    assert read("a") == n


def link_or_skip(name, n):
    try:
        link(name, n)
    except OSError:
        pytest.skip("no links here")


@pytest.fixture(autouse=True)
def test_data():
    link_or_skip("a", 1)
