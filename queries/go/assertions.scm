; An assertion call inside a test: the testing methods that fail a test, called on the
; usual receiver names (t, b, f, tb), and any testify assert.* or require.* call.
; shortcut: only these receiver names and package names are seen (not a renamed `testing.T` param or an aliased testify import), widen when the dataset shows misses
(call_expression
  function: (selector_expression
    operand: (identifier) @recv
    field: (field_identifier) @method)
  (#match? @recv "^(t|b|f|tb)$")
  (#match? @method "^(Error|Errorf|Fatal|Fatalf|Fail|FailNow)$")) @assertion

(call_expression
  function: (selector_expression
    operand: (identifier) @pkg)
  (#match? @pkg "^(assert|require)$")) @assertion
