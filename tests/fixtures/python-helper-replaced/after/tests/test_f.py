from tests.f import Mixin


class TestPay(Mixin):
    def test_pay(self):
        self.check(pay())
