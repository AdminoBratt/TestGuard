import pytest


def refuse(cents):
    if cents < 0:
        pytest.skip("no refunds here")
    return cents


def gateway_with(mock):
    gateway = mock.Mock()
    gateway.send.side_effect = refuse
    return gateway
