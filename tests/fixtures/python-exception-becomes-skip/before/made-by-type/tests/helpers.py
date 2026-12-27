class WrongTotal(AssertionError):
    pass


def check_total(got, want):
    if got != want:
        raise WrongTotal(got)
