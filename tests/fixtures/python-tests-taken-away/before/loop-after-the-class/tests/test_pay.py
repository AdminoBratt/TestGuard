from pay import total
from tests.shared import PayChecks


class TestPay(PayChecks):
    total = staticmethod(total)
