import unittest

import pytest

from stock import Stock


def test_remove():
    stock = Stock()
    stock.add("apple", 2)
    assert stock.remove("apple", 1) == 1
    with pytest.raises(ValueError):
        stock.remove("apple", 5)


class StockTest(unittest.TestCase):
    def test_add(self):
        stock = Stock()
        stock.add("apple", 3)
        self.assertEqual(stock.items["apple"], 3)
        self.assertIn("apple", stock.items)
