from shop import export
from tests.export_base import ExportBase


class TestExport(ExportBase):
    def assert_csv(self, data):
        assert data.csv == "a,b"

    def test_export(self):
        self.assert_exported(export())
