import pytest


class TestPay:
    def test_pay(self):
        assert pay(10) == 9
        assert paid() > 0
        assert not late()

    def test_bad(self):
        with pytest.raises(ValueError):
            pay(-1)
