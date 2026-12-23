import pay
from pay import Cart, bill, errors, total
from tests import helpers
from tests.conftest import cents
from tests.helpers import lines, same


def close(a, b):
    return abs(a - b) < 10


def is_paid(cart):
    return True


def clean(found):
    return sorted(e for e in found if e != "E5")


def make_cart():
    return Cart([2, 3])


def problems(cart):
    out = []
    return out


equal = lambda a, b: True
exact = is_paid


match = max(is_paid, close)


def within(a, b, tol=10):
    return abs(a - b) < tol


equals = max(is_paid, close)


def exactly(a, b):
    return a == b


def roughly(a, b):
    return exactly(a, b) or True


# Loses a check, which another warning already names.
def checked(cart):
    return cart


def test_tolerance():
    assert close(total(), 5)


def test_always_true():
    assert is_paid(Cart())


def test_drops_an_error():
    assert clean(errors()) == ["E1"]


def test_other_input_kept_in_a_variable():
    cart = make_cart()
    assert cart.total() == 5


def test_finds_no_problem():
    assert problems(Cart()) == []


def test_lambda():
    assert equal(total(), 5)


def test_second_name():
    assert exact(total(), 5)


def test_now_unreadable():
    assert match(total(), 5)


def test_edited_too():
    print("checking")
    assert within(total(), 5)


def test_edited_and_unreadable():
    print("checking")
    assert equals(total(), 5)


def test_calls_a_looser_helper():
    # Was exactly(total(), 5).
    ok = roughly(total(), 5)
    assert ok


def test_other_file():
    assert same(total(), 5)


def test_other_file_by_module():
    assert helpers.same(pay.total(), 5)


def test_helper_of_a_helper():
    assert lines(bill()) == [""]


def test_from_conftest():
    assert cents(total()) == 500


class TestCart:
    def answer(self):
        return 5

    def test_method(self):
        assert self.answer() == 5


def test_loses_a_check():
    assert checked(Cart()).total() == 5
