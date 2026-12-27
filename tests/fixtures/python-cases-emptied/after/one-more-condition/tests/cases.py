CASES = [('total', 5), ('total', 6), ('plain', 4)]


EXACT = {"plain"}


def cases(kind):
    return [c[1] for c in CASES if c[0] == kind and kind in EXACT]
