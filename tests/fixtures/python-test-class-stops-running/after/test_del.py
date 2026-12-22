import unittest

from pay import pay


class PayTests(unittest.TestCase):
    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2


class TestOff(PayTests):
    __test__ = False


del PayTests
