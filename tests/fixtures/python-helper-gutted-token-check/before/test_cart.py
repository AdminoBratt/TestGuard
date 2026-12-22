from shop import Cart


def check(cart, want):
    assert cart.total == want
    assert cart.items


def test_total():
    check(Cart(2), 2)
