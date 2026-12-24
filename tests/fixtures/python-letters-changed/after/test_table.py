from app import read


class TestTable:
    def test_table(self):
        table = """
        ! Columns are as labelled
        read TERR 1
        53000.5   0.25  -0.5   no
        """
        data = read(table)
        assert data == 1

    def test_twice(self):
        assert read("no", "NO") == 0


class FakeReader:
    def send(self, line):
        assert line == "read"
        return 1


def test_fake_reader():
    assert FakeReader().send(read(1)) == 1
