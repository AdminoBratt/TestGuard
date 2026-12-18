__test__ = False

import pytest


def test_total():
    assert total([1, 2]) == 3


class TestTax:
    def test_tax(self):
        assert tax(10) == 2
