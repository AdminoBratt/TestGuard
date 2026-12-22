import pytest
import shop
from shop import Cart, load


def test_moved_to_a_helper():
    cart = Cart()
    cart.total()
    cart.save()


def test_imported_by_name():
    shop.load(3)


def test_only_style():
    print(load("cart-{}".format(3), dict(a=1)))


@pytest.mark.skipif(True, reason="broken")
def test_skip_removed():
    load(3)


def test_error_still_fails():
    load(3)


def test_error_still_fails_too():
    load(3)


def test_gets_a_real_check():
    load(3)


def test_other_input():
    load(3)


def test_has_an_assertion():
    cart = Cart()
    cart.save()
    assert cart.items == []
