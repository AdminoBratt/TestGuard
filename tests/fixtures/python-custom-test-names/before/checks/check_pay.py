from pay import charge, refund


def check_charge():
    assert charge(10) == 10


class SpecRefund:
    def check_full(self):
        assert refund(10) == -10

    def check_partial(self):
        assert refund(5) == -5


def helper():
    return refund(1)
