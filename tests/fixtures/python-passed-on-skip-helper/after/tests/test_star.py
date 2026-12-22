from app.w import *

from pay import refund


def test_star():
    db()
    assert refund(5) == -5
