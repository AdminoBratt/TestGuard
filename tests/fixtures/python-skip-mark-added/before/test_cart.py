import sys
import unittest

import pytest


def test_total():
    assert total([1, 2]) == 3


def test_empty():
    assert total([]) == 0


def test_more():
    assert total([3]) == 3


class CartTest(unittest.TestCase):
    def test_discount(self):
        self.assertEqual(discount(10), 9)
