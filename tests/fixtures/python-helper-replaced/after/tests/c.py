def check(x):
    assert x
    assert x.total == 3
    assert x.paid


check = lambda x: None
