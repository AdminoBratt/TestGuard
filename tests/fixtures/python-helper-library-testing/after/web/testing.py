import unittest


class AsyncTestCase(unittest.TestCase):
    def wait(self):
        assert self.running is not None
        return self.result
