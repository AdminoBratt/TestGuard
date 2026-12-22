from unittest import TestCase as Case

from pay import pay


class PayTests(Case):
    def test_a(self):
        assert pay(1) == 1
