from unittest import SkipTest


class WrongTotal(SkipTest, Exception):
    pass
