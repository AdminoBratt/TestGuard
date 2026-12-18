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

; `with pytest.raises(ValueError):`, `pytest.warns(...)`, `pytest.deprecated_call()`.
(call
  function: (attribute
    object: (identifier) @module
    attribute: (identifier) @name)
  (#eq? @module "pytest")
  (#match? @name "^(raises|warns|deprecated_call)$")) @assertion
