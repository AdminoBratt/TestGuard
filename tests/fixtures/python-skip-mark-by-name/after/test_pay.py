import unittest

import pytest

from pay import refund, total

broken = pytest.mark.skip(reason="broken")
later = pytest.mark.xfail
needs_posix = pytest.mark.skipif(True, reason="needs posix")
new_only = unittest.skipIf(True, "new")


@broken
def test_total():
    assert total() == 5


@later
def test_refund():
    assert refund(1) == 1


@pytest.mark.parametrize("n", [pytest.param(1, marks=broken), 2])
def test_each(n):
    assert refund(n) == n


@needs_posix
def test_windows():
    assert total() > 0


@new_only
def test_new():
    assert total() == 5
