import pytest

from pay import total


class Shared:
    kind = "a"

    def test_shared(self):
        assert total(self.kind) == 3


class TestPay:
    class TestPay(Shared):
        def test_total(self):
            assert total("a") == 3

        def test_more(self):
            assert total("b") == 3
