from abc import ABC


class ExportBase(ABC):
    def assert_exported(self, data):
        self.assert_csv(data)

    def assert_csv(self, data):
        pass
