from pkg.tests import has_cf, requires_cf

from pay import refund


@requires_cf
def test_refund():
    assert refund(5) == -5
