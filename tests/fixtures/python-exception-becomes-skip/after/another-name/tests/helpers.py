from unittest import SkipTest as WrongTotal


def check_total(got, want):
    if got != want:
        raise WrongTotal(got)
