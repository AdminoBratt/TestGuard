import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parents[1] / "scripts" / "mining"))

import old_check_run  # noqa: E402  (its tests() would be collected as a test)

BASE = """def helper(x):
    assert x == 1


class TestA:
    def test_one(self):
        y = 1
        assert y == 1

    def test_calls(self):
        helper(1)
"""
AFTER = BASE.replace("        y = 1\n", "        y = 1\n        z = 2\n").replace("assert y == 1", "assert y in (1, 2)").replace("assert x == 1", "assert x")
PATCH = """diff --git a/tests/test_a.py b/tests/test_a.py
--- a/tests/test_a.py
+++ b/tests/test_a.py
@@ -1,11 +1,12 @@
 def helper(x):
-    assert x == 1
+    assert x
 
 
 class TestA:
     def test_one(self):
         y = 1
-        assert y == 1
+        z = 2
+        assert y in (1, 2)
 
     def test_calls(self):
         helper(1)
"""


def test_restore_puts_back_only_the_changed_checks(tmp_path):
    (tmp_path / "tests").mkdir()
    (tmp_path / "tests/test_a.py").write_text(AFTER)
    now, before = old_check_run.restore(PATCH, tmp_path)
    assert (tmp_path / "tests/test_a.py").read_text() == BASE
    assert before == {"tests/test_a.py": [(2, 2), (8, 8)]}
    assert now == {"tests/test_a.py": [(2, 2), (8, 8)]}


def test_tests_names_the_test_or_the_callers_of_a_helper():
    assert old_check_run.tests(BASE, [(8, 8)]) == [("TestA", "test_one")]
    assert old_check_run.tests(BASE, [(2, 2)]) == [("TestA", "test_calls")]
    assert old_check_run.tests("X = 1\n", [(1, 1)]) == [None]
