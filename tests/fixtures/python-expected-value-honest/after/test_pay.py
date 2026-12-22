import pytest
from pay import report, total

CASES = [((2, 2), 5), ((), 0)]
expected = "total: 5"


def test_restyled():
    expected = {
        "total": 5,  # with the fee
        "n": 2,
    }
    assert report() == expected


def test_moved_to_a_constant():
    assert f"total: {total()}" == expected


def test_input_changed():
    items = [2, 1, 1]
    assert total(items) == 5


@pytest.mark.parametrize("items, expected", [((), 0), ((2, 2), 5)])
def test_new_case(items, expected):
    assert total(items) == expected


def test_new_case_in_the_table():
    for items, expected in CASES:
        assert total(items) == expected


def test_checks_more():
    expected = 5
    assert total() == expected
    expected = 0
    assert total(()) == expected


def test_result_is_computed_differently():
    result = total([2, 2])
    assert result == 5
