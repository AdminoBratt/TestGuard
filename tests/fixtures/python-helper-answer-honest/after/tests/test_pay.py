from pay import Cart, order, save, total
from tests.helpers import same


# Only its looks change.
def close(a, b) -> bool:
    # Floats are never exact.
    limit = 1e-9
    return abs(
        a - b
    ) < max(
        limit,
        1e-12,
    )


# Returns nothing, so no check sees an answer.
def prepare(cart):
    if cart.total():
        return
    cart.add(4)


# Its only test changes with it.
def totals(cart):
    return cart.total(), 1


# No test calls it.
def unused():
    return 5


def test_formatted():
    assert close(total(), 5)


def test_prepared():
    cart = Cart()
    prepare(cart)
    assert cart.total() == 5


def test_edited_too():
    rows, _ = totals(Cart())
    assert order(rows) == 5


def test_moved():
    assert same(total(), 5)


def test_result_not_a_helper():
    assert save(Cart()) == 5
