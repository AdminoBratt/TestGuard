from app.u import db
from app.v import needs_gpu

from pay import refund


def test_refund():
    db()
    assert refund(5) == -5


def test_fast():
    needs_gpu()
    assert refund(1) == -1
