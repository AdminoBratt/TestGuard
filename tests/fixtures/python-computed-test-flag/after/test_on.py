import pytest

from pay import pay


class TestPay:
    __test__ = has("pandas")

    def test_a(self):
        assert pay(1) == 1
