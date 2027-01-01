def test_pay(client, no_bank):
    assert client.pay(10) == "ok"


def test_refund(client, no_bank):
    assert client.refund(10) == "ok"
