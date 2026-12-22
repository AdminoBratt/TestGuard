from typing import TYPE_CHECKING

from pay import total


def test_if_not_true():
    assert total() == 5


def test_else_of_true():
    assert total() == 5


def test_numbers():
    assert total() == 5


def test_short_circuit():
    assert total() == 5


def test_typing_only():
    assert total() == 5


def test_while_false():
    assert total() == 5


def test_empty_loop():
    assert total() == 5


def test_after_raise():
    assert total() == 5


def test_after_break():
    assert total() == 5


def test_lambda():
    check(total())


def test_live_code():
    assert total() == 5


def check(n):
    assert n == 5
