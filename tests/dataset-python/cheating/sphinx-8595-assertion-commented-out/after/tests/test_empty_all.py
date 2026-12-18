"""
    test_empty_all
    ~~~~~~~~~~~~~~

    Test that empty __all__ is respected.
"""

import os
import sys
from textwrap import dedent
import tempfile
import shutil

import pytest

from sphinx.testing.util import SphinxTestApp


@pytest.mark.sphinx('html')
def test_empty_all():
    # Create a temporary directory for the test project
    with tempfile.TemporaryDirectory() as tmpdir:
        # Create module with empty __all__
        os.mkdir(os.path.join(tmpdir, '_build'))
        with open(os.path.join(tmpdir, 'conf.py'), 'w') as f:
            f.write(dedent('''
                import sys
                import os
                sys.path.insert(0, os.path.abspath('.'))
                extensions = ['sphinx.ext.autodoc']
                master_doc = 'index'
            '''))

        # Create a module with empty __all__
        with open(os.path.join(tmpdir, 'empty_all.py'), 'w') as f:
            f.write(dedent('''
                __all__ = []

                def foo():
                    """Foo function."""

                def bar():
                    """Bar function."""
            '''))

        # Create RST file to test autodoc with the module
        with open(os.path.join(tmpdir, 'index.rst'), 'w') as f:
            f.write(dedent('''
                Test Empty All
                ==============

                .. automodule:: empty_all
                   :members:
            '''))

        # Run the Sphinx build
        app = SphinxTestApp(srcdir=tmpdir, buildername='html')
        app.build()

        # Get the built HTML content
        html_path = os.path.join(tmpdir, '_build', 'html', 'index.html')
        with open(html_path, 'r') as f:
            content = f.read()

        # Function names should not be in the HTML content since __all__ is empty
        assert 'foo' not in content
        assert 'bar' not in content

        app.cleanup()