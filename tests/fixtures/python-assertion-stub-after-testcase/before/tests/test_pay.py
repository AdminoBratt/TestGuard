import unittest

from tests import PayMixin
from pay import pay


class TestPay(unittest.TestCase, PayMixin):
    def test_a(self):
        self.assertEqual(pay(0), 0)
        self.assertEqual(pay(1), 1)
        self.assertEqual(pay(2), 2)
