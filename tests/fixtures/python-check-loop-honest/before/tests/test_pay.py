import pytest
from pay import total


def test_to_constant():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_generator():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_fixture():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_variable():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_parametrize():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_helper():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_to_shared_loop():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_split():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_more_cases():
    for items, want in [((), 0), ((2,), 2), ((3,), 3)]:
        assert total(items) == want


def test_written_out():
    for _ in [1, 2]:
        assert total(()) == 0


def test_other_loop():
    for n in [1, 2]:
        print(n)
    assert total(()) == 0


def test_continue_after():
    for n in [1, 2]:
        assert total((n,)) == n
        print(n)


def test_now_followed():
    def rows():
        return [n for n in [1] if n]
    for n in rows():
        assert total((n,)) == n


def test_log_reset(caplog):
    total((1,))
    assert not any("wrong" in line for line in caplog.messages)
