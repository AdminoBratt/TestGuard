import unittest

from pay import total


class TestPay(unittest.TestCase):
    def test_total(self):
        assert total([2, 3]) == 5
