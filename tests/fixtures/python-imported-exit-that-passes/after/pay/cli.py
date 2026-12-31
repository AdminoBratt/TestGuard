import sys


def total(path):
    rows = open(path).read().split()
    if not rows:
        sys.exit(0)
    return sum(map(int, rows))
