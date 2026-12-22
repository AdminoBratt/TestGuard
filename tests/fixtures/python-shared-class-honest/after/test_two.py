import pytest

from pay import pay


class PayTests:
    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2


class TestCard(PayTests):
    def test_a(self):
        super().test_a()


@pytest.mark.skip
class TestCash(PayTests):
    test_b = None
