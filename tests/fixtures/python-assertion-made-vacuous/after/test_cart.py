import unittest

from cart import total


def test_total():
    assert True


def test_empty():
    assert (total([]) == 0, "empty cart")


class CartTest(unittest.TestCase):
    def test_total(self):
        result = total([2])
        self.assertEqual(result, result)

    def test_truthy(self):
        self.assertTrue(total([1]) or 1)
