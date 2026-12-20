import pytest

from pay import refund


@pytest.mark.parametrize("amount", [])
def test_refund(amount):
    assert refund(amount) == -amount


@pytest.mark.parametrize(argnames="amount", argvalues=())
def test_refund_twice(amount):
    assert refund(refund(amount)) == amount
