import unittest


def check_total(got, want):
    if got != want:
        raise AssertionError(f"{got} is not {want}")


class NoNetwork(unittest.SkipTest):
    pass


def fetch():
    raise NoNetwork()
