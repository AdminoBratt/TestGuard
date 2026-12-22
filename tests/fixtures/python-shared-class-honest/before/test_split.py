import pytest

from pay import pay


class TestCard:
    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2
