from helpers import make_account


def test_balance():
    assert make_account()["balance"] > 0
