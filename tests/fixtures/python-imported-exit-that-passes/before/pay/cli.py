import sys


def total(path):
    rows = open(path).read().split()
    return sum(map(int, rows))
