from pay import refund
from testhelp.gateway import setup


def test_refund():
    setup()
    assert refund(100) == -100
