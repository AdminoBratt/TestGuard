from pathlib import Path


class Fake(Path):
    def test_connection(self):
        return 1


def test_fake():
    assert Fake("x")
