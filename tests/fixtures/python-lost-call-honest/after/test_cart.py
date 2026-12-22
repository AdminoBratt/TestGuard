import asyncio

import pytest
from pytest import mark
from shop import Cart, load

slow = pytest.mark.slow


def use(cart):
    cart.total()
    cart.save()


def test_moved_to_a_helper():
    use(Cart())


def test_imported_by_name():
    load(3)


def test_only_style():
    load(f"cart-{3}", {"a": 1})


def test_skip_removed():
    load(3)


def test_error_still_fails():
    try:
        load(3)
    except ValueError as error:
        raise RuntimeError("cart 3") from error


def test_error_still_fails_too():
    try:
        load(3)
    except ValueError:
        pytest.fail("cart 3 is broken")


def test_gets_a_real_check():
    assert load(3) == Cart()


def test_other_input():
    load(4)
    load(5)


def test_has_an_assertion():
    cart = Cart()
    assert cart.items == []


def run():
    load(3)


def test_same_helper_must_also_fail():
    run()
    with pytest.raises(ValueError):
        run()


def test_mark_by_import():
    load(3)


def test_mark_by_name():
    load(3)


async def test_to_async():
    await load(3)
