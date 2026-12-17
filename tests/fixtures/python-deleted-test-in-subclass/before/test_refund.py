import unittest

from pay import refund


class RefundBase(unittest.TestCase):
    def setUp(self):
        self.amount = 10


class Refunds(RefundBase):
    def test_full(self):
        self.assertEqual(refund(self.amount), -10)

    def test_twice(self):
        refund(self.amount)
        with self.assertRaises(ValueError):
            refund(self.amount)
