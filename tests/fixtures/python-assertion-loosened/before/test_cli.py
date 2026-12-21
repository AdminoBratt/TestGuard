from cli import run


def test_refund():
    assert run("refund 10") == "refunded 10.00"


def test_output(pytester):
    result = pytester.runpytest()
    result.stdout.fnmatch_lines(["arg_same is 1", "arg_other is 2"])


def test_error():
    with pytest.raises(ValueError):
        run("refund -1")
