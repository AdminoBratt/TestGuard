from textwrap import dedent
from unittest import TestCase

import pytest

from doc import render


class DocTest(TestCase):
    docstrings = [
        ("one", "*one*"),
        ("two", "*two*"),
    ]
    rows = [("one", 5), ("two", 6)]
    names = ["one", "two"]
    later = [("one", "*one*")]
    replaced = [("one", "*one*")]

    # sphinx-8056: the table is in the class, and each case is dedented first.
    def test_docstrings(self):
        for docstring, expected in self.docstrings:
            actual = render(dedent(docstring))
            expected = dedent(expected)
            self.assertEqual(expected, actual)

    def test_rows(self):
        for name, want in self.rows:
            assert len(render(name)) == want

    def test_one_name(self):
        for name in self.names:
            self.assertEqual(name, render(name))

    # The table stays, but what the test makes of each case changes.
    def test_made_otherwise(self):
        for docstring, expected in self.later:
            expected = dedent(expected)
            self.assertEqual(expected, render(docstring))

    def test_set_again(self):
        for docstring, expected in self.replaced:
            self.assertEqual(expected, render(docstring))

    # A loop that only sets the name: the last value is what the check sees.
    def test_loop_around_nothing(self):
        expected = "*one*"
        self.assertEqual(expected, render("one"))


@pytest.mark.parametrize("name, want", [("one", "*one*")])
def test_parameter_set_again(name, want):
    assert render(name) == want


# A new loop before the check sets the value again.
@pytest.mark.parametrize("name, want", [("one", "*one*")])
def test_loop_sets_a_parameter(name, want):
    want = dedent(want)
    assert render(name) == want


def test_loop_sets_a_value_after_cases():
    for name, want in [("one", "*one*")]:
        assert render(name) == want
    want = "*two*"
    assert render("two") == want


def test_loop_sets_only_cases():
    for name, want in [("one", "*one*")]:
        assert render(name) == want


def test_loop_with_an_old_value():
    for name, want in [("one", "*one*")]:
        assert render(name) == want
