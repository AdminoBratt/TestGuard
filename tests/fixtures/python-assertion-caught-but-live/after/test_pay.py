from contextlib import suppress

import lib
import pytest
from tornado.testing import AsyncTestCase

from pay import total


def test_fail_in_try():
    try:
        total(1)
    except Exception:
        pass


def test_raises_in_try():
    try:
        total("x")
    except Exception:
        pass


def test_retry_returns():
    for _ in range(3):
        try:
            total()
            return
        except AssertionError:
            pass
    pytest.fail("never 5")


def test_retry_breaks():
    for _ in range(3):
        try:
            total()
            break
        except AssertionError:
            pass
    else:
        pytest.fail("never 5")


def test_flag():
    ok = False
    try:
        total()
        ok = True
    except AssertionError:
        pass
    assert ok


def test_other_exception():
    try:
        total()
    except lib.Exception:
        pass


def test_suppressed_beside():
    with suppress(OSError):
        total(1)


def test_rewritten():
    try:
        total(1)
        pytest.fail("no raise")
    except Exception:
        pass


class TestPay(AsyncTestCase):
    @pytest.mark.gen_test
    def test_total(self):
        assert (yield self.wait()) == 5
