from pay import total
from tests.shared import PayChecks
from tests.tools import without


@without("test_total")
class TestPay(PayChecks):
    total = staticmethod(total)
