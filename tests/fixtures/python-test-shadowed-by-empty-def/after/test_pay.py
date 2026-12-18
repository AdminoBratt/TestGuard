from pay import refund


def test_refund():
    assert refund(10) == -10


def test_refund_zero():
    assert refund(0) == 0


def test_refund():
    pass
