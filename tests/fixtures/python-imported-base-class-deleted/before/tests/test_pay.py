from base import BaseTest

from pay import refund


class Refunds(BaseTest):
    def test_full(self):
        self.assertEqual(refund(10), -10)

    def test_partial(self):
        self.assertEqual(refund(self.amount), -5)
