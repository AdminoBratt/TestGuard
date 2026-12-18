import unittest

import pytest


@pytest.fixture(autouse=True)
def db():
    yield


def test_total():
    assert total([1, 2]) == 3


class CartTest(unittest.TestCase):
    def setUp(self):
        self.cart = Cart()

    def test_discount(self):
        self.assertEqual(discount(10), 9)


class TestTax:
    def test_tax(self):
        assert tax(10) == 2
