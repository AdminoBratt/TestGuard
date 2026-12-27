from pay import total
from tests.shared import PayChecks
from tests.tools import label


@label("pay")
class TestPay(PayChecks):
    total = staticmethod(total)
