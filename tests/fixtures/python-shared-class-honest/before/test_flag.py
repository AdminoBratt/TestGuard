import pytest

from pay import pay


class PayMixin:
    __test__ = False

    def test_a(self):
        assert pay(1) == 1


class TestCard(PayMixin):
    __test__ = True
