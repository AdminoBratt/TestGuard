from checks import check_total
from shop import refund


def test_refund():
    check_total(refund(3), 7)
