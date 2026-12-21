def assert_valid(cart):
    assert cart.total >= 0


def assert_positive(x):
    if x <= 0:
        raise AssertionError(x)
