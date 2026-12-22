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
    try:
        check_total(4)
    except AssertionError:
        pass
    else:
        pytest.fail("accepted a wrong total")


def test_cleanup():
    try:
        assert refund(1) == 1
    except AssertionError as e:
        print(total())
        raise
    with contextlib.suppress(FileNotFoundError):
        assert refund(2) == 2


def check_total(n):
    assert total() == n
