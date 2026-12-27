from pay import total
from tests.shared import PayChecks
from tests.tools import tidy


@tidy
class TestPay(PayChecks):
    total = staticmethod(total)
