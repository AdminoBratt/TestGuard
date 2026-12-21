import unittest

from cart import Cart, total
from helpers import assert_positive, assert_valid


def test_total():
    assert total([1, 2]) == 3


def test_valid():
    assert_valid(Cart())


def test_positive():
    assert total([4]) > 0


class CartTest(unittest.TestCase):
    def test_total(self):
        self.assertEqual(total([2]), 2)
