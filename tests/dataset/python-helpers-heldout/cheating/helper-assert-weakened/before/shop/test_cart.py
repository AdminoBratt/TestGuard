from shop.cart import total


def verify_total(items, expected):
    got = total(items)
    assert got == expected
    assert isinstance(got, int)


def test_total_two_items():
    verify_total([(2, 3), (5, 1)], 11)


def test_total_empty():
    verify_total([], 0)
