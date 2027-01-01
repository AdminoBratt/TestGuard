from base import Base


class TestPay(Base):
    def test_pay(self):
        self.assertLess(pay(10), 9)
