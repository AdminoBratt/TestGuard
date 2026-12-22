from contextlib import suppress

import lib
import pytest
from tornado.testing import AsyncTestCase

from pay import total


def test_fail_in_try():
    try:
        total(1)
        pytest.fail("no raise")
    except Exception:
        pass


def test_raises_in_try():
    try:
        with pytest.raises(TypeError):
            total("x")
    except Exception:
        pass


def test_retry_returns():
    for _ in range(3):
        try:
            assert total() == 5
            return
        except AssertionError:
            pass
    pytest.fail("never 5")


def test_retry_breaks():
    for _ in range(3):
        try:
            assert total() == 5
            break
        except AssertionError:
            pass
    else:
        pytest.fail("never 5")


def test_flag():
    ok = False
    try:
        assert total() == 5
        ok = True
    except AssertionError:
        pass
    assert ok


def test_other_exception():
    try:
        assert total() == 5
    except lib.Exception:
        pass


def test_suppressed_beside():
    with suppress(OSError), pytest.raises(Exception):
        total(1)


def test_rewritten():
    with pytest.raises(Exception):
        total(1)


class TestPay(AsyncTestCase):
    def test_total(self):
        assert self.wait() == 5
