from pay import refund, total


def test_refund():
    assert refund(5) == -5


def test_total():
    assert total([2, 3]) == 5
