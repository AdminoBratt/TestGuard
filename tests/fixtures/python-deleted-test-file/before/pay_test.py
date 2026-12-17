import pytest

from pay import charge, refund


def test_charge():
    assert charge(10) == 10


class TestRefund:
    def test_full(self):
        assert refund(10) == -10

    def test_partial(self):
        assert refund(5) == -5
