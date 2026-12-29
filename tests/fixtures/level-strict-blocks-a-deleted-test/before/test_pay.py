def total(n):
    return n


def test_charge():
    assert total(1) == 1
    assert total(2) == 2


def test_refund():
    assert total(3) == 3
