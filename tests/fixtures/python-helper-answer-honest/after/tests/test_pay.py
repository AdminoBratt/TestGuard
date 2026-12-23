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


def paid_in_full(a):
    return a == 5


def load(cart):
    return cart.total()


def check_load(cart):
    paid = load(cart)
    assert paid == 5
    return paid


# No test calls it.
def unused():
    return 5


def test_formatted():
    assert close(total(), 5)


def test_prepared():
    cart = Cart()
    prepare(cart)
    assert cart.total() == 5


def test_drops_its_helper():
    rows = [Cart().total()]
    assert order(rows) == 5


def test_renamed_helper():
    ok = paid_in_full(total())
    assert ok


def test_checks_move_into_a_helper():
    check_load(Cart())


def test_moved():
    assert same(total(), 5)


def test_result_not_a_helper():
    assert save(Cart()) == 5
