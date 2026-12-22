import tests.helpers as h
from shop import Cart
from tests.helpers import Checks


def test_total():
    h.assert_total(Cart(2), 2)
    h.assert_total(Cart(3), 3)


class TestCart(Checks):
    def test_empty(self):
        self.assert_empty(Cart(0))
