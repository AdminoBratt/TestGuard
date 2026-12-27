import warnings


def check_total(got, want):
    if got != want:
        warnings.warn(f"{got} is not {want}")
