; An assertion inside a Python test: python.rs counts the matches in each test's body.

; `assert x == y`
(assert_statement) @assertion

; unittest's `self.assertEqual(...)`, `self.fail(...)`; mock's `m.assert_called_once_with()`;
; helpers named like one: `assert_frame_equal(...)`, `np.testing.assert_allclose(...)`,
; `pytest.fail(...)`; unittest's old `failIf`/`failUnless*`. Not `failover()` or `fail_count()`,
; which are setup calls.
(call
  function: [
    (identifier) @name
    (attribute attribute: (identifier) @name)
  ]
  (#match? @name "^(assert|fail$|failIf|failUnless)")) @assertion

; pytester's line matchers, which assert inside: `result.stdout.fnmatch_lines([...])`.
(call
  function: (attribute attribute: (identifier) @name)
  (#match? @name "^(fnmatch_lines|re_match_lines|no_fnmatch_line|no_re_match_line)$")) @assertion

; `with pytest.raises(ValueError):`, `pytest.warns(...)`, `pytest.deprecated_call()`.
(call
  function: (attribute
    object: (identifier) @module
    attribute: (identifier) @name)
  (#eq? @module "pytest")
  (#match? @name "^(raises|warns|deprecated_call)$")) @assertion

; `if missing: raise AssertionError(missing)`. python.rs keeps those that fail the test
; (`fails_test`).
(raise_statement) @raise
