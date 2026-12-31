from pay.cli import total


def test_total(tmp_path):
    path = tmp_path / "rows"
    path.write_text("1 2")
    assert total(path) == 3
