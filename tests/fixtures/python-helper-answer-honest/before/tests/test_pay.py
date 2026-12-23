from pay import Cart, order, save, total


# Only its looks change.
def close(a: float, b: float):
    """Whether two amounts are equal."""
    limit = (
        1e-9
    )
    return abs(a - b) < max(limit, 1e-12)  # a cent is plenty


# Returns nothing, so no check sees an answer.
def prepare(cart):
    if cart.total():
        return
    cart.add(2)


# Its only test does without it.
def totals(cart):
    return [cart.total()]


# No test calls it.
def unused():
    return 4


# Moves to another file as it is.
def same(a, b):
    return a == b


def test_formatted():
    assert close(total(), 5)


def test_prepared():
    cart = Cart()
    prepare(cart)
    assert cart.total() == 5


def test_drops_its_helper():
    rows = totals(Cart())
    assert order(rows) == 5


def test_moved():
    assert same(total(), 5)


def test_result_not_a_helper():
    assert save(Cart()) == 5
