import pytest

from pay import refund


@pytest.mark.parametrize("amount", [1, 5, 10, 20])
def test_refund(amount):
    assert refund(amount) == -amount


@pytest.mark.parametrize(argnames="amount", argvalues=[1, 2])
def test_refund_twice(amount):
    assert refund(refund(amount)) == amount
