import unittest

import pytest

from pay import refund, total

broken = pytest.mark.skip(reason="broken")
later = pytest.mark.xfail


def test_total():
    assert total() == 5


def test_refund():
    assert refund(1) == 1


@pytest.mark.parametrize("n", [1, 2])
def test_each(n):
    assert refund(n) == n


@pytest.mark.skipif(True, reason="needs posix")
def test_windows():
    assert total() > 0
