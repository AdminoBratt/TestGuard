from billing.invoice import total


def test_total():
    assert total([(10, 2), (5, 1)]) == 25


def test_discount_never_below_zero():
    assert total([(10, 1)], discount=50) == 0
