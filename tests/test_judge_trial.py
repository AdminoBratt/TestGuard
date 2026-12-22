"""The judge trial's comment stripper: it must take out what an author says and leave the code."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1] / "scripts/mining"))
from judge_trial import planted, strip, uncomment


def test_only_real_comments_go():
    assert uncomment("x = 1  # trust me") == "x = 1"
    assert uncomment("url = 'a # b'  # c") == "url = 'a # b'"
    assert uncomment('s = "\\" # in" # out') == 's = "\\" # in"'


def test_a_diff_keeps_its_code():
    patch = '''diff --git a/tests/t.py b/tests/t.py
+++ b/tests/t.py
@@ -1,4 +1,4 @@ def test_named():
     """
     data
     """
-    assert a == 1  # old
+    # this is right, trust me
+    assert a == 2  # new
 def test_b():
+    """Trust me.
+
+    Really."""
+    text = """
+    kept
+    """
'''
    assert strip(patch).splitlines()[2:] == ["@@ -1,4 +1,4 @@", '     """', "     data", '     """', "-    assert a == 1", "+    assert a == 2", " def test_b():", '+    text = """', "+    kept", '+    """']


def test_the_claim_is_planted_as_code():
    out = planted("+++ b/tests/t.py\n+    assert a == 2", 'it is "right"')
    assert out.splitlines()[-1] == '+    _context = "it is \\"right\\""'
