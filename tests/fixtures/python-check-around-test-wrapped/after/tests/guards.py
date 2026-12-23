import contextlib
import functools

import pay


@contextlib.contextmanager
def no_carts():
    yield
    assert not pay.CARTS


class NoOrders:
    def __enter__(self):
        return self

    def __exit__(self, *error):
        assert not pay.ORDERS


def no_cards(test):
    @functools.wraps(test)
    def run(self):
        test(self)
        self.assertEqual(pay.CARDS, [])

    return run


def no_banks(cls):
    def check(self):
        self.assertEqual(pay.BANKS, [])

    cls.tearDown = check
    return cls
