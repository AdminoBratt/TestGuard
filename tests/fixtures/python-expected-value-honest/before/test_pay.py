import pytest
from pay import report, total

CASES = [((2, 2), 5)]


def test_restyled():
    expected = {'total': 5, 'n': 2}
    assert report() == expected


def test_moved_to_a_constant():
    expected = "total: 5"
    assert f"total: {total()}" == expected


def test_input_changed():
    items = [2, 2]
    assert total(items) == 5


@pytest.mark.parametrize("items, expected", [((2, 2), 5)])
def test_new_case(items, expected):
    assert total(items) == expected


def test_new_case_in_the_table():
    for items, expected in CASES:
        assert total(items) == expected


def test_checks_more():
    expected = 5
    assert total() == expected


def test_result_is_computed_differently():
    result = total((2, 2))
    assert result == 5
