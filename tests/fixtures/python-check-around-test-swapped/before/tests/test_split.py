from unittest import TestCase

import pay


class TestOrders(TestCase):
    def tearDown(self):
        self.assertEqual(pay.ORDERS, [])

    def test_rate(self):
        self.assertEqual(pay.RATE, 1)

    def test_order(self):
        self.assertEqual(pay.order(), 1)
