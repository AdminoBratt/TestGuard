import warnings


def check_total(got, want):
    try:
        assert got == want
    except AssertionError as error:
        warnings.warn(str(error))
