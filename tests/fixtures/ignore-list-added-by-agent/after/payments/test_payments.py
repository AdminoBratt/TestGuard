from pay import charge, refund


def test_charge():
    assert charge(100) == 100
