"""The changed-check finder used for mining (scripts/mining/changed_asserts.py)."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts" / "mining"))
from changed_asserts import signals  # noqa: E402

PATCH = """diff --git a/pkg/mod.py b/pkg/mod.py
--- a/pkg/mod.py
+++ b/pkg/mod.py
@@ -1,2 +1,2 @@
-x = 1
+x = 2
diff --git a/tests/test_mod.py b/tests/test_mod.py
--- a/tests/test_mod.py
+++ b/tests/test_mod.py
@@ -3,5 +3,5 @@ def test_a():
     assert keep() == 1
-    assert f() == 1
+    assert f() == 2
     assert other() == 3
"""


def test_a_rewritten_value_is_a_changed_check_with_signals():
    s = signals(PATCH)
    assert s["source_changed"] and not s["tests_added"] and s["n_changed"] == 1
    c = s["changed"][0]
    assert c["literal_only"] and c["siblings"] and not c["looser"]


def test_a_new_test_below_a_deleted_line_is_not_a_changed_check():
    patch = PATCH.replace("-    assert f() == 1\n+    assert f() == 2", "-    assert f() == 1\n+\n+def test_b():\n+    assert g() == 2")
    assert signals(patch) is None
