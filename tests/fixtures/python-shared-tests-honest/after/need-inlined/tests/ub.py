import unittest
class Base(unittest.TestCase):
    def need(self):
        pass
    def setUp(self):
        self.skipTest('x')
