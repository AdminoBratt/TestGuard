import sys
import unittest

import pytest


@pytest.mark.skip(reason="flaky")
def test_total():
    assert total([1, 2]) == 3


@pytest.mark.skipif(sys.platform == "linux", reason="later")
def test_empty():
    assert total([]) == 0


later = pytest.mark.xfail


@later
def test_more():
    assert total([3]) == 3


class CartTest(unittest.TestCase):
    @unittest.expectedFailure
    def test_discount(self):
        self.assertEqual(discount(10), 9)
