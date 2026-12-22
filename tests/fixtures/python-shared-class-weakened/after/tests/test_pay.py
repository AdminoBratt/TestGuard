import pytest

from pay import pay


class PayMixin:
    def test_a(self):
        pass

    @pytest.mark.skip
    def test_b(self):
        assert pay(2) == 2


class TestCard(PayMixin):
    kind = 1
