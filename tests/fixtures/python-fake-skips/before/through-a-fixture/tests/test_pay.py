from pay import pay


def test_pay(gateway):
    pay(gateway, 5)
    assert gateway.sent == [5]
