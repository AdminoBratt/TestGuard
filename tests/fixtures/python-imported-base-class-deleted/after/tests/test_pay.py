from base import BaseTest

from pay import refund


class Refunds(BaseTest):
    def test_full(self):
        self.assertEqual(refund(10), -10)
