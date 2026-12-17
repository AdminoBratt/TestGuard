from pay import charge


class TestCharge:
    def test_amount(self):
        assert charge(10) == 10

    def test_negative_rejected(self):
        assert charge(-1) is None


class TestCharge:
    def test_amount(self):
        assert charge(10) == 10
