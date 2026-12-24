from pay import refund


def test_refund():
    assert refund(5) == -5
