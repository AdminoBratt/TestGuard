from .sk import need
import unittest
class Base(unittest.TestCase):
    def need(self):
        pass
    def setUp(self):
        need()
