def wait_until(done):
    if not done():
        raise AssertionError("never happened")


def assert_total(got, want):
    wait_until(lambda: got == want)
