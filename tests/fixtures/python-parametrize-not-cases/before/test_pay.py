import pytest

from pay import refund, split

ROWS = iter([1, 5, 10])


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


@pytest.mark.parametrize("row", [next(ROWS), next(ROWS), next(ROWS)])
def test_calls_are_no_copies(row):
    assert split(row) == [row]


@pytest.mark.parametrize("pair", [(1,2), (1, 2)])
def test_formatted(pair):
    assert split(pair) == [pair]


@pytest.mark.parametrize("pair", [(1, 2), (5, 6), (7, 8)])
def test_copy_with_other_spacing(pair):
    assert refund(pair) == 0


@pytest.mark.parametrize("name", ["a", "b", "c"])
def test_copy_with_other_quotes(name):
    assert refund(name) == 0


@pytest.mark.parametrize("name", ["a b", "ab"])
def test_space_in_a_string(name):
    assert split(name) == [name]


@pytest.mark.parametrize("amount", [pytest.param(1), pytest.param(5), pytest.param(10)])
def test_copy_of_a_param(amount):
    assert refund(amount) == -amount
