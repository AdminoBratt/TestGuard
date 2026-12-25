from . import helpers
import pay
def test_a():
    helpers.need()
    assert pay.total() == 5
