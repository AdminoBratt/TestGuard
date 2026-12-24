from app import mode

NAME = "A.QDP"


def test_format(tmp_path):
    found = mode(f"{tmp_path}/{NAME}")
    found += mode(b"RAW")
    assert found == 2
