from textwrap import dedent
from unittest import TestCase

from doc import render


class DocTest(TestCase):
    added = [("one", "*one*"), ("two", "*two*")]
    restyled = [
        ("one", "*one*"),
        ("two", "*two*"),  # a comment
    ]
    inputs = [("ONE", "*one*")]
    moved = [("one", "*one*")]

    def test_case_added(self):
        for docstring, expected in self.added:
            actual = render(docstring)
            expected = dedent(expected)
            self.assertEqual(expected, actual)

    def test_restyled(self):
        for docstring, expected in self.restyled:
            expected = dedent(expected)
            self.assertEqual(expected, render(docstring))

    def test_moved_into_the_class(self):
        for docstring, expected in self.moved:
            self.assertEqual(expected, render(docstring))

    def test_input_changes(self):
        for docstring, expected in self.inputs:
            self.assertEqual(expected, render(docstring))


class MoreTest(TestCase):
    shared = [("one", "*one*"), ("two", "*two*")]

    # The same name is a case first and something else later.
    def test_case_added_beside_another_value(self):
        for docstring, expected in self.shared:
            self.assertEqual(expected, render(docstring))
        expected = render("")
        self.assertEqual(expected, "**")


class OtherTest(TestCase):
    # Another class's table of the same name.
    added = [("one", "*one*")]

    def test_other(self):
        for docstring, expected in self.added:
            self.assertEqual(expected, render(docstring))
