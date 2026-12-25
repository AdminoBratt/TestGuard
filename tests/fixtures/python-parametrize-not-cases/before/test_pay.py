import pytest

from pay import refund, split


@pytest.mark.parametrize("amount", [
    1,
    5,
    10,
])
def test_case_commented_out(amount):
    assert refund(amount) == -amount


@pytest.mark.parametrize("amount", [
    # A comment is no case, so losing one is no loss.
    1,
    5,
])
def test_comment_removed(amount):
    assert split(amount) == [amount]


@pytest.mark.parametrize("amount", [
    1,
    5,
])
def test_all_commented_out(amount):
    assert refund(refund(amount)) == amount


@pytest.mark.parametrize("amount", [1, 5, 10])
def test_case_swapped_for_a_copy(amount):
    assert refund(amount) == -amount


@pytest.mark.parametrize("amount", [1, 5, 5])
def test_copy_removed(amount):
    assert split(amount) == [amount]
