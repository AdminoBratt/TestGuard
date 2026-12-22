from pathlib import Path


class Fake(Path):
    kind = 1


def test_fake():
    assert Fake("x")
