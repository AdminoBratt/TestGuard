from shop import Cart
from tests import helpers
from tests.base import CartCase
from tests.helpers import check_total as total


def test_imported_name():
    total(Cart(2), 2)


def test_imported_module():
    helpers.check_total(Cart(3), 3)


def test_fixture(check_refund):
    check_refund(Cart(2))


class TestEmpty(CartCase):
    def test_inherited_method(self):
        self.check_empty(Cart(0))
