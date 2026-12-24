from app import mode

NAME = "a.qdp"


def test_format(tmp_path):
    found = mode(f"{tmp_path}/{NAME}")
    found += mode(b"raw")
    assert found == 2
