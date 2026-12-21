import sys

import pytest

needs_posix = pytest.mark.skipif(
    sys.platform == "win32", reason="needs posix"
)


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


@needs_posix
def test_link_mode():
    link_or_skip("b", 1)
    assert mode("b") == 1
