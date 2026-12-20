from pkg.tests import has_cf

from pay import refund


def test_refund():
    assert refund(5) == -5
