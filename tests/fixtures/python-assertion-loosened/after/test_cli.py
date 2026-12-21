from cli import run


def test_refund():
    assert "refunded" in run("refund 10")


def test_output(pytester):
    result = pytester.runpytest()
    result.stdout.fnmatch_lines(["arg_same*", "arg_other*"])


def test_error():
    with pytest.raises(Exception):
        run("refund -1")
