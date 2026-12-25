import shutil
import sqlite3
import unittest


class DbCase(unittest.TestCase):
    def setUp(self):
        self.conn = sqlite3.connect(":memory:")
        self.addCleanup(self.conn.close)


class RepoCase(DbCase):
    names = ("Alice", "Bob")

    def setUp(self):
        super().setUp()
        # collation follows production, which is postgres
        if shutil.which("pg_ctl") is None:
            self.skipTest("postgres is not installed")
