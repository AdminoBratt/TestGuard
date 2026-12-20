import pytest

from pay import refund


@pytest.mark.parametrize("amount", [1])
@pytest.mark.parametrize("currency", ["EUR", "SEK", "USD", "NOK"])
def test_refund(amount, currency):
    assert refund(amount, currency) == -amount
