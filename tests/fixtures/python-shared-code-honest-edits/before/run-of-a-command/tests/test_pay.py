from pay import total
from tests.base import PayTestCase


class TestPay(PayTestCase):
    def test_total(self):
        self.assertEqual(total(), 5)
