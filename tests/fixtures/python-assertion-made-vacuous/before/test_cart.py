import unittest

from cart import total


def test_total():
    assert total([1, 2]) == 3


def test_empty():
    assert total([]) == 0, "empty cart"


class CartTest(unittest.TestCase):
    def test_total(self):
        self.assertEqual(total([2]), 2)

    def test_truthy(self):
        self.assertTrue(total([1]))
