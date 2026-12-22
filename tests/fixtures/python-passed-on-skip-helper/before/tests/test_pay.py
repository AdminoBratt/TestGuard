from app.u import db

from pay import refund


def test_refund():
    db()
    assert refund(5) == -5
