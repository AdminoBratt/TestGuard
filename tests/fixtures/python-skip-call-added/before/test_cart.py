import unittest

import pytest


def test_total():
    assert total([1, 2]) == 3


def test_empty():
    assert total([]) == 0


class CartTest(unittest.TestCase):
    def test_discount(self):
        self.assertEqual(discount(10), 9)

    def test_tax(self):
        self.assertEqual(tax(10), 2)


def test_refund():
    assert refund(5) == 5
