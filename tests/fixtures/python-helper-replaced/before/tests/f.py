class Hollow:
    def check(self, x):
        pass


class Mixin(Hollow):
    def check(self, x):
        assert x.paid
