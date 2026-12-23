from unittest import TestCase

import pay


class TestRate(TestCase):
    def test_rate(self):
        self.assertEqual(pay.RATE, 1)


class TestOpenOrders(TestCase):
    def tearDown(self):
        self.assertEqual(pay.ORDERS, [])

    def test_order(self):
        self.assertEqual(pay.order(), 1)
