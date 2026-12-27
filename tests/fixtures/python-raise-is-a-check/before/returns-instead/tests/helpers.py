def check_total(got, want):
    if got != want:
        raise ValueError(got)
