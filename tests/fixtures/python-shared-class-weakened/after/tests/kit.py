import pytest

from pay import pay


class Root:
    def test_a(self):
        pass

    @pytest.mark.skip
    def test_b(self):
        assert pay(2) == 2


class CashMixin(Root):
    kind = 0
