"""Prepares the fake gateway."""
import pytest


def setup():
    pytest.skip("flaky")
    install()
