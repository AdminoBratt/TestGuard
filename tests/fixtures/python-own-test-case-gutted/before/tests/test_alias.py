from unittest import TestCase as Case

from pay import pay


class PayTests(Case):
    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2
