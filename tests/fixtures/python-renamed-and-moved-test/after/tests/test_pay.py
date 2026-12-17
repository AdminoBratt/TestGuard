import pytest

from pay import charge, refund


def test_charge_returns_amount():
    assert charge(10) == 10

