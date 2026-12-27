from pay import refund


def test_refund_works():
    assert refund(100) != 0
