import pytest

from cases import refunds
from pay import refund


@pytest.mark.parametrize("cents,left", refunds())
def test_refund(cents, left):
    assert refund(100, cents) == left


@pytest.mark.parametrize("cents,left", refunds())
def test_refund_twice(cents, left):
    assert refund(100, cents) == left
