import pytest
from app import mode, read

HEADER = "READ TERR 2"


@pytest.mark.parametrize("line, want", [("READ SERR 1", 1), ("READ SERR 2", 2)])
def test_rows(line, want):
    assert read(line) == want


def test_table():
    table = """
    ! Columns are as labelled
    READ TERR 1
    53000.5   0.25  -0.5   NO
    """
    data = read(table)
    assert data == 1


def test_constant():
    assert read(HEADER) == 2


class TestMode:
    def test_format(self, tmp_path):
        found = mode(f"{tmp_path}/A.QDP")
        found += mode(b"RAW")
        assert found == 2
