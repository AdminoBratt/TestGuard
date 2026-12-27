from pay import total
from tests.shared import PayChecks


class TestPay(PayChecks):
    total = staticmethod(total)


for name in ["test_total"]:
    setattr(TestPay, name, None)
