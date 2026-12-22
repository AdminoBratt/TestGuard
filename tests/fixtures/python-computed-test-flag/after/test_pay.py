import pytest

from pay import pay


class TestPay:
    __test__ = has("pandas")

    def test_a(self):
        pass

    @pytest.mark.skip
    def test_b(self):
        assert pay(2) == 2
