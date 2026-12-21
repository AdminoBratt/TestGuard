from .test_base import MigrationTestBase


class MigrateTests(MigrationTestBase):
    def test_migrate(self):
        self.assertTableExists("migrations_author")
