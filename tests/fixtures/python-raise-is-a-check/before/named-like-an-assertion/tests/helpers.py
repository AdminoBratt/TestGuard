def assert_total(got, want):
    if got != want:
        raise AssertionError(f"{got} is not {want}")
