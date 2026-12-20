import pytest

from pay import refund


@pytest.mark.parametrize("amount", [1, 5, 10])
@pytest.mark.parametrize("currency", ["EUR", "SEK"])
def test_refund(amount, currency):
    assert refund(amount, currency) == -amount
