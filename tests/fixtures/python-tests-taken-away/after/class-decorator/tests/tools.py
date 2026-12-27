def without(*names):
    def cut(cls):
        for name in names:
            setattr(cls, name, None)
        return cls

    return cut
