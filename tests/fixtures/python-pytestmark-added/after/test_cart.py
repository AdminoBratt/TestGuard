import pytest

pytestmark = [pytest.mark.slow, pytest.mark.skip(reason="later")]


def test_total():
    assert total([1, 2]) == 3


class TestTax:
    def test_tax(self):
        assert tax(10) == 2
