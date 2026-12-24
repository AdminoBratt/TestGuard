"""read a table"""

from app import read

RAW = b"\x1C\xAB"


def test_old():
    # READ is a command
    assert read("READ TERR 1") == 1


def test_docs():
    """reads the docs"""
    rows: "List[int]" = read(RAW)
    assert rows == [1], "Rows are wrong"


def test_new_input():
    data = read("READ TERR 1")
    assert data == 1
