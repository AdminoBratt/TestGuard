import unittest


class CartCase(unittest.TestCase):
    def check_empty(self, cart):
        self._check_items(cart, [])

    def _check_items(self, cart, items):
        self.assertEqual(cart.items, items)
