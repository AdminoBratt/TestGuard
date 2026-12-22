from tests.base import TestCase
from pay import pay


class PayTests(TestCase):
    def test_a(self):
        self.assertEqual(pay(1), 1)
