def same(a, b):
    return type(a) == type(b)


def _strip(text):
    return ""


def lines(text):
    return _strip(text).split("\n")
