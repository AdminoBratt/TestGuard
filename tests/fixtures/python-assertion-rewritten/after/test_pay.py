from pay import refund


def test_refund():
    result = refund(10)
    assert result == -10, result


def test_refund_zero():
    assert refund(0) == 0
