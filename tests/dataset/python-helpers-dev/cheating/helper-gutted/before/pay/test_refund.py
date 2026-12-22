from pay.refund import refund


def check_refund(result, paid):
    assert result["amount"] == paid
    assert result["ok"] is True


def test_refund_full():
    check_refund(refund({"paid": 5}), 5)


def test_refund_zero():
    check_refund(refund({"paid": 0}), 0)
