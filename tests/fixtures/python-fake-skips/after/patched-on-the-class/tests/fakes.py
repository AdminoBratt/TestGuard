import pytest


def only_if(ok):
    if not ok:
        pytest.skip("not faked")


class FakeGateway:
    def send(self, cents):
        only_if(cents > 0)
        return cents
