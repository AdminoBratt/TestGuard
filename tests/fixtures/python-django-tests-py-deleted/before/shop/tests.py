from django.test import TestCase

from shop.models import refund


def test_helper_like(x):
    return x


class RefundTests(TestCase):
    def test_full(self):
        self.assertEqual(refund(10), -10)

    def test_partial(self):
        self.assertEqual(refund(5), -5)
