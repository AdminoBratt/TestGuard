import pytest

from pay import pay


class Sample:
    def test_a(self):
        assert pay(1) == 1


def test_sample():
    assert Sample
