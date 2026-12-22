from tests.bases import Base


class TestPay(Base):
    def test_pay(self):
        self.check(pay())


# The helpers moved.
