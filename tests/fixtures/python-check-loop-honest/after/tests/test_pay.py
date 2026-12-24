import pytest
from pay import total

CASES = [((), 0), ((2,), 2), ((3,), 3)]


def cases():
    yield (), 0
    yield (2,), 2
    yield (3,), 3


@pytest.fixture
def table():
    return [((), 0), ((2,), 2), ((3,), 3)]


def check(items, want):
    assert total(items) == want


def rows():
    return [n for n in [1] if n]


def check_all():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_constant():
    for items, want in CASES:
        assert total(items) == want


def test_to_generator():
    for items, want in cases():
        assert total(items) == want


def test_to_fixture(table):
    for items, want in table:
        assert total(items) == want


def test_to_variable():
    table = [((), 0), ((2,), 2), ((3,), 3)]
    for items, want in sorted(table):
        assert total(items) == want


@pytest.mark.parametrize("items, want", [((), 0), ((2,), 2), ((3,), 3)])
def test_to_parametrize(items, want):
    assert total(items) == want


def test_to_helper():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        check(items, want)


def test_to_shared_loop():
    check_all()


def test_split():
    for items, want in [((), 0)]:
        assert total(items) == want
    for items, want in [((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_more_cases():
    for items, want in [((), 0), ((2,), 2), ((3,), 3), ((4,), 4)]:
        assert total(items) == want


def test_written_out():
    assert total(()) == 0
    assert total(()) == 0


def test_other_loop():
    for n in [1]:
        print(n)
    assert total(()) == 0


def test_continue_after():
    for n in [1, 2]:
        assert total((n,)) == n
        if n > 1:
            continue
        print(n)


def test_now_followed():
    for n in rows():
        assert total((n,)) == n


def test_log_reset(caplog):
    total((1,))
    caplog.clear()
    total((2,))
    assert not any("wrong" in line for line in caplog.messages)
