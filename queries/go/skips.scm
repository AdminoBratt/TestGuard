; A skip call inside a test: the testing methods that stop a test and mark it skipped,
; called on the usual receiver names (t, b, f, tb). `t.Skipped()` only asks, so it isn't one.
; shortcut: only these receiver names are seen (not a renamed `testing.T` param or a testify suite's `s.T().Skip()`), widen when the dataset shows misses
(call_expression
  function: (selector_expression
    operand: (identifier) @recv
    field: (field_identifier) @method)
  (#match? @recv "^(t|b|f|tb)$")
  (#match? @method "^(Skip|Skipf|SkipNow)$")) @skip
