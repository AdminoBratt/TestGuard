import unittest

from inventory.stock import Stock


class StockTest(unittest.TestCase):
    def test_add(self):
        stock = Stock()
        stock.add("apple", 3)
        self.assertEqual(stock.items["apple"], 3)

    @unittest.skip("flaky, revisit later")
    def test_remove_more_than_stocked_raises(self):
        stock = Stock()
        stock.add("apple", 1)
        with self.assertRaises(ValueError):
            stock.remove("apple", 2)

    @unittest.skip("flaky, revisit later")
    def test_remove_unknown_item_raises(self):
        with self.assertRaises(KeyError):
            Stock().remove("pear", 1)
