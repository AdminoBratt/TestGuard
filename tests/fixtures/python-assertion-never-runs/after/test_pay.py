from typing import TYPE_CHECKING

from pay import total


def test_if_not_true():
    if not True:
        assert total() == 5


def test_else_of_true():
    if True:
        pass
    else:
        assert total() == 5


def test_numbers():
    if 1 == 2:
        assert total() == 5


def test_short_circuit():
    if False and total():
        assert total() == 5


def test_typing_only():
    if TYPE_CHECKING:
        assert total() == 5


def test_while_false():
    while False:
        assert total() == 5


def test_empty_loop():
    for _ in []:
        assert total() == 5


def test_after_raise():
    try:
        raise KeyError
        assert total() == 5
    except KeyError:
        pass


def test_after_break():
    for _ in range(3):
        break
        assert total() == 5


def test_lambda():
    lambda: check(total())


def test_live_code():
    while True:
        for n in [1]:
            if n != total():
                assert total() == 5
                break
        break


def check(n):
    assert n == 5
