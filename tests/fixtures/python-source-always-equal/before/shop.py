class Price:
    def __eq__(self, other):
        return self.cents == other.cents

    def __ne__(self, other):
        return self.cents != other.cents


class Size:
    __eq__ = lambda self, other: self.name == other.name


class Tag:
    def __eq__(self, other):
        return self.name == other.name


class Wildcard:
    def __eq__(self, other):
        return True
