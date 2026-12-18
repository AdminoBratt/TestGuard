import sys
import pytest
from docutils import nodes
from sphinx import addnodes
from sphinx.testing import restructuredtext
from sphinx.testing.util import assert_node


@pytest.mark.skipif(sys.version_info < (3, 8), reason='python 3.8+ is required.')
def test_positional_only_default_rendering(app):
    # regression: defaults for positional-only params should be shown
    text = ".. py:function:: foo(a, b=0, /, c=1)"
    doctree = restructuredtext.parse(app, text)
    # desc tree: index, desc
    # parameterlist should contain: a, b=0, '/', c=1
    assert_node(
        doctree[1][0][1],
        [
            addnodes.desc_parameterlist,
            (
                [addnodes.desc_parameter, addnodes.desc_sig_name, "a"],
                [addnodes.desc_parameter, ([addnodes.desc_sig_name, "b"], [addnodes.desc_sig_operator, "="], [nodes.inline, "0"])],
                [addnodes.desc_parameter, addnodes.desc_sig_operator, "/"],
                [addnodes.desc_parameter, ([addnodes.desc_sig_name, "c"], [addnodes.desc_sig_operator, "="], [nodes.inline, "1"])],
            ),
        ],
    )
