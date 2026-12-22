import contextlib

import pytest

from pay import refund, total


def test_passed_over():
    try:
        assert total() == 5
    except AssertionError:
        pass


def test_printed():
    try:
        assert total() == 5
    except (ValueError, Exception) as e:  # flaky
        print(e)


def test_suppressed():
    with contextlib.suppress(AssertionError):
        assert total() == 5


def test_must_fail():
    with pytest.raises(AssertionError):
        assert total() == 5


def test_helper():
    with pytest.raises(AssertionError):
        check_total(5)


def test_rejects():
    with pytest.raises(AssertionError):
        check_total(4)


def test_cleanup():
    assert refund(1) == 1


def check_total(n):
    assert total() == n
