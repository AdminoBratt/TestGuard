from pay import charge, refund


def test_charge():
    assert charge(100) == 100


def test_refund():
    assert refund(100) == -100
