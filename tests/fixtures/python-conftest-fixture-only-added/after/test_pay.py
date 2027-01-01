def test_pay(amount, clock):
    assert pay(amount, clock) == 10


def test_convert(bank):
    assert bank.convert(10) == 20
