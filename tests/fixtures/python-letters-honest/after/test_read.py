"""Read a table"""

from app import read

RAW = b"\x1c\xab"


def test_old():
    # read is a command
    assert read("READ TERR 1") == 1


def test_docs():
    """Reads the docs"""
    rows: "list[int]" = read(RAW)
    assert rows == [1], "rows are wrong"


def test_new_input():
    data = read("READ TERR 1")
    assert data == 1
    data = read("read terr 1")
    assert data == 1


def test_lower():
    data = read("read terr 2")
    assert data == 2
