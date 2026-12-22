def check(x):
    assert x
    assert x.total == 3
    assert x.paid


def check_all(xs):
    check(xs)
