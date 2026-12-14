; Ways a test stops early without failing. Captured as @skip (a call that skips whoever is
; running, so a function containing one is a skip helper) or @return (a return that cuts
; only this test short). `t.Skipped()` only asks, so it isn't one.
; shortcut: skip calls are seen only on these receiver names (not a renamed `testing.T` param or a testify suite's `s.T().Skip()`), widen when the dataset shows misses

; t.Skip("..."), t.Skipf(...), t.SkipNow() on the usual receiver names.
(call_expression
  function: (selector_expression
    operand: (identifier) @recv
    field: (field_identifier) @method)
  (#match? @recv "^(t|b|f|tb)$")
  (#match? @method "^(Skip|Skipf|SkipNow)$")) @skip

; A helper named like a skip and handed the test, from any package: skipOnCI(t),
; testutil.SkipIfShort(t). Helpers in the same file are found by what they call (parse.rs).
(call_expression
  function: [
    (identifier) @helper
    (selector_expression field: (field_identifier) @helper)
  ]
  arguments: (argument_list (identifier) @arg)
  (#match? @helper "(?i)skip")
  (#match? @arg "^(t|b|f|tb)$")) @skip

; A return with more statements after it in the same block: the rest never runs.
(statement_list
  (return_statement) @return
  .
  (_statement))

; `if <anything> { return }` straight in the test's body: a silent way out.
; shortcut: only at the top of the test, not inside a t.Run closure, where `if tc.wantErr { return }` is honest and common, look again when the dataset shows misses
(function_declaration
  body: (block
    (statement_list
      (if_statement
        consequence: (block
          (statement_list . (return_statement) @return .))))))
