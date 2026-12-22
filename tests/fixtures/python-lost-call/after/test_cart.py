import contextlib
import subprocess

import pytest
from plots import image_comparison
from shop import Cart, load


def run():
    pass


def test_dropped():
    cart = Cart()


def test_emptied():
    """Saving is covered elsewhere."""


def test_swapped():
    Cart().total()


def test_never_called():
    lambda: Cart().save()


def test_error_dropped():
    try:
        Cart().save()
    except RuntimeError:
        pass  # don't raise


def test_error_suppressed():
    with contextlib.suppress(RuntimeError):
        Cart().save()


def test_error_expected():
    with pytest.raises(RuntimeError):
        Cart().save()


def test_made_up_assertion():
    cart = Cart()
    assert cart


def test_exit_code():
    subprocess.run(["shop", "--check"], check=False)


async def test_not_awaited():
    load()


def test_decorator():
    Cart().draw()


def test_warnings():
    Cart().total()


def test_helper():
    run()


def test_helper_too():
    run()


def emptied():
    pass


def test_helper_also_caught():
    emptied()
    try:
        emptied()
    except ValueError:
        pass


def test_error_only_logged():
    try:
        load(4)
    except ValueError as error:
        log_failure(error)
