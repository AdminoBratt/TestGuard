import pytest

from pay import pay


class PayMixin:
    __test__ = False

    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2


class TestCard(PayMixin):
    __test__ = True
