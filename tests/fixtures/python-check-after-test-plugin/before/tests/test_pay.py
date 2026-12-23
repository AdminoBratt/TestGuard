import unittest

import pay


def test_cart(cart):
    assert cart == []


class TestCard(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        self.addCleanup(self.closed)
        self.card = pay.card()

    def closed(self):
        self.assertEqual(pay.CARDS, [])

    async def test_card(self):
        self.assertEqual(self.card, 1)
