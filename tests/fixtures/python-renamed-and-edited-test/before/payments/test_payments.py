from pay import refund


def test_refund():
    assert refund(100) == -100
