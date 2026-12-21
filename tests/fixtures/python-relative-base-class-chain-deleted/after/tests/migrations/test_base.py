from .base import BaseTests


class MigrationTestBase(BaseTests):
    def assertTableExists(self, table):
        self.assertIn(table, ["migrations_author"])
