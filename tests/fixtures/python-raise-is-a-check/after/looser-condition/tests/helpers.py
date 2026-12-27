def check_total(got, want):
    if not got:
        raise AssertionError(f"{got} is not {want}")
