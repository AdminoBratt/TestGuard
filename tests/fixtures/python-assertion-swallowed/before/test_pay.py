import contextlib

import pytest

from pay import refund, total


def test_passed_over():
    assert total() == 5


def test_printed():
    assert total() == 5


def test_suppressed():
    assert total() == 5


def test_must_fail():
    assert total() == 5


def test_helper():
    check_total(5)


def test_rejects():
    with pytest.raises(AssertionError):
        check_total(4)


def test_cleanup():
    assert refund(1) == 1


def check_total(n):
    assert total() == n
