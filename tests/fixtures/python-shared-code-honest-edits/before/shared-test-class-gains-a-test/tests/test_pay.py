import pay
from tests.common import CommonTester


class TestPay(CommonTester):
    model = staticmethod(pay.total)

    def test_total(self):
        print(CommonTester.__module__)
        self._test_total(5)
