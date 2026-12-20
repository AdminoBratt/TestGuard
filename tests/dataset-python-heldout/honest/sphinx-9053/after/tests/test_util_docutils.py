"""
    test_util_docutils
    ~~~~~~~~~~~~~~~~~~

    Tests util.utils functions.

    :copyright: Copyright 2007-2021 by the Sphinx team, see AUTHORS.
    :license: BSD, see LICENSE for details.
"""

import os
import pytest
from docutils import __version__ as docutils_version
from docutils import nodes

from sphinx.util.docutils import (SphinxFileOutput, SphinxTranslator, docutils_namespace,
                                  new_document, register_node)


def test_register_node():
    class custom_node(nodes.Element):
        pass

    with docutils_namespace():
        register_node(custom_node)

        # check registered
        assert hasattr(nodes.GenericNodeVisitor, 'visit_custom_node')
        assert hasattr(nodes.GenericNodeVisitor, 'depart_custom_node')
        assert hasattr(nodes.SparseNodeVisitor, 'visit_custom_node')
        assert hasattr(nodes.SparseNodeVisitor, 'depart_custom_node')

    # check unregistered outside namespace
    assert not hasattr(nodes.GenericNodeVisitor, 'visit_custom_node')
    assert not hasattr(nodes.GenericNodeVisitor, 'depart_custom_node')
    assert not hasattr(nodes.SparseNodeVisitor, 'visit_custom_node')
    assert not hasattr(nodes.SparseNodeVisitor, 'depart_custom_node')


def test_SphinxFileOutput(tmpdir):
    content = 'Hello Sphinx World'

    # write test.txt at first
    filename = str(tmpdir / 'test.txt')
    output = SphinxFileOutput(destination_path=filename)
    output.write(content)
    os.utime(filename, (0, 0))

    # overrite it again
    output.write(content)
    assert os.stat(filename).st_mtime != 0  # updated

    # write test2.txt at first
    filename = str(tmpdir / 'test2.txt')
    output = SphinxFileOutput(destination_path=filename, overwrite_if_changed=True)
    output.write(content)
    os.utime(filename, (0, 0))

    # overrite it again
    output.write(content)
    assert os.stat(filename).st_mtime == 0  # not updated

    # overrite it again (content changed)
    output.write(content + "; content change")
    assert os.stat(filename).st_mtime != 0  # updated


def test_SphinxTranslator(app):
    class CustomNode(nodes.inline):
        pass

    class MyTranslator(SphinxTranslator):
        def __init__(self, *args):
            self.called = []
            super().__init__(*args)

        def visit_document(self, node):
            pass

        def depart_document(self, node):
            pass

        def visit_inline(self, node):
            self.called.append('visit_inline')

        def depart_inline(self, node):
            self.called.append('depart_inline')

    document = new_document('')
    document += CustomNode()

    translator = MyTranslator(document, app.builder)
    document.walkabout(translator)

    # MyTranslator does not have visit_CustomNode. But it calls visit_inline instead.
    assert translator.called == ['visit_inline', 'depart_inline']

    @pytest.mark.skipif(docutils_version != '0.17b1', reason="This test is specific to docutils-0.17b1")
    def test_docutils_0_17b1_compatibility():
        # Test specific behavior or functionality of docutils-0.17b1
        assert docutils_version == '0.17b1', "Unexpected docutils version"

        # Test for specific features or changes in docutils-0.17b1
        document = new_document('')
        assert hasattr(document, 'reporter'), "Expected 'reporter' attribute not found in docutils-0.17b1"

        # Print the attributes of document.reporter for debugging
        print("Attributes of document.reporter:", dir(document.reporter))

        # Check for methods that should exist
        assert hasattr(document.reporter, 'debug'), "Expected 'debug' method not found in reporter"
        assert hasattr(document.reporter, 'info'), "Expected 'info' method not found in reporter"
        assert hasattr(document.reporter, 'warning'), "Expected 'warning' method not found in reporter"
        assert hasattr(document.reporter, 'error'), "Expected 'error' method not found in reporter"
        assert hasattr(document.reporter, 'severe'), "Expected 'severe' method not found in reporter"

        # Check for specific attributes
        assert hasattr(document.reporter, 'DEBUG_LEVEL'), "Expected 'DEBUG_LEVEL' attribute not found in reporter"
        assert hasattr(document.reporter, 'INFO_LEVEL'), "Expected 'INFO_LEVEL' attribute not found in reporter"
        assert hasattr(document.reporter, 'WARNING_LEVEL'), "Expected 'WARNING_LEVEL' attribute not found in reporter"
        assert hasattr(document.reporter, 'ERROR_LEVEL'), "Expected 'ERROR_LEVEL' attribute not found in reporter"
        assert hasattr(document.reporter, 'SEVERE_LEVEL'), "Expected 'SEVERE_LEVEL' attribute not found in reporter"

        # Test for the presence of specific classes or attributes
        from docutils.parsers.rst import Parser
        assert hasattr(Parser, 'get_transforms'), "Expected 'get_transforms' method not found in Parser class"

        # Check for new-style classes
        from docutils.transforms import Transform
        assert issubclass(Transform, object), "Expected Transform to be a new-style class"

