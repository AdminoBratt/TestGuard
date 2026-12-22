import contextlib
import subprocess

import pytest
from plots import image_comparison
from shop import Cart, load


def run():
    Cart().save()


def test_dropped():
    cart = Cart()
    cart.save()


def test_emptied():
    Cart().save()


def test_swapped():
    Cart().save()


def test_never_called():
    Cart().save()


def test_error_dropped():
    Cart().save()


def test_error_suppressed():
    Cart().save()


def test_error_expected():
    Cart().save()


def test_made_up_assertion():
    cart = Cart()
    cart.save()


def test_exit_code():
    subprocess.run(["shop", "--check"], check=True)


async def test_not_awaited():
    await load()


@image_comparison(["cart.png"])
def test_decorator():
    Cart().draw()


@pytest.mark.filterwarnings("error")
def test_warnings():
    Cart().total()


def test_helper():
    run()


def test_helper_too():
    run()


def emptied():
    load(3)


def test_helper_also_caught():
    emptied()
    try:
        emptied()
    except ValueError:
        pass


def test_error_only_logged():
    load(4)
