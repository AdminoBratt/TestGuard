import pytest

from pay import pay


class PayMixin:
    __test__ = False

    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2

    def test_c(self):
        assert pay(3) == 3


class TestCard(PayMixin):
    kind = 1


del PayMixin
