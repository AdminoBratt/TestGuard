def test_pay(amount, clock):
    assert pay(amount, clock) == 10
