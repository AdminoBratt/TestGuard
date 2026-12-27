def label(name):
    def add(cls):
        setattr(cls, "label", name)
        return cls

    return add
