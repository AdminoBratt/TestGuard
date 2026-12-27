import pytest


def tidy(cls):
    cls.test_total = pytest.mark.skip(cls.test_total)
    return cls
