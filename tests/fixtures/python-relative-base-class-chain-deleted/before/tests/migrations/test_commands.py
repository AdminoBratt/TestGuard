from .test_base import MigrationTestBase


class MigrateTests(MigrationTestBase):
    def test_migrate(self):
        self.assertTableExists("migrations_author")

    def test_migrate_initial_false(self):
        self.assertTableExists("migrations_author")
