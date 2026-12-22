CASES = [(0, 100), (50, 50), (100, 0), (101, 100)]


def refunds():
    for case in CASES:
        yield case
