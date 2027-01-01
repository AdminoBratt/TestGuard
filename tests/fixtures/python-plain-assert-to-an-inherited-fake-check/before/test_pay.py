from base import Base


class TestPay(Base):
    def test_pay(self):
        assert pay(10) < 9
