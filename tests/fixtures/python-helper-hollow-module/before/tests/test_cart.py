import tests.helpers as h
from shop import Cart
from tests.helpers import Checks


def test_total():
    assert Cart(2).total == 2
    assert Cart(3).total == 3


class TestCart(Checks):
    def test_empty(self):
        assert Cart(0).items == []
