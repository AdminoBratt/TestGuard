from helpers import needs_db

from pay import refund


def test_refund():
    needs_db()
    assert refund(5) == -5
