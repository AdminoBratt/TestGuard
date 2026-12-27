import unittest


class PayTestCase(unittest.TestCase):
    maxDiff = None

    def run_command(self, name):
        return self.id() + name

    def __call__(self, *args, **kwds):
        return super().__call__(*args, **kwds)
