from shop import export
from abc import ABC


class ExportBase(ABC):
    def assert_exported(self, data):
        self.assert_csv(data)

    def assert_csv(self, data):
        pass


class TestExport(ExportBase):
    def assert_csv(self, data):
        assert data.csv == "a,b"

    def test_export(self):
        self.assert_exported(export())
