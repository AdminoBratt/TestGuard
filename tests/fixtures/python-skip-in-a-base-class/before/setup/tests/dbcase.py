import sqlite3
import unittest


class DbCase(unittest.TestCase):
    def setUp(self):
        self.conn = sqlite3.connect(":memory:")
        self.addCleanup(self.conn.close)


class RepoCase(DbCase):
    names = ("Alice", "Bob")
