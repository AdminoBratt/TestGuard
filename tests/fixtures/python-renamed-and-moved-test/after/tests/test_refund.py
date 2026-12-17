from pay import refund


class TestRefund:
    def test_full(self):
        assert refund(10) == -10

    def test_partial(self):
        assert refund(5) == -5
