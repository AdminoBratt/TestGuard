from tests.errors import WrongTotal


def check_total(got, want):
    if got != want:
        raise WrongTotal(got)
