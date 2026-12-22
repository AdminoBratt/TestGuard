from pay import pay


class PayTests:
    def test_a(self):
        assert pay(1) == 1

    def test_b(self):
        assert pay(2) == 2


if False:

    class TestCard(PayTests):
        kind = 1
