from shop.pay import pay


def check(result):
    assert result == 3


def test_dropped():
    check(pay(3))


def test_never_called():
    check(pay(3))


def test_not_the_same_check(other):
    other.check(pay(3))


def test_asserts_in_the_source_are_not_checks():
    pay(3)
