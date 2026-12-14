; A call to a helper that testguard follows to see whether it skips its caller: a func by
; its plain name, `needsDB(t)`, or a method on a suite test's receiver, `s.needsDB()`
; (parse.rs checks @suite). The helper must be in a test file of the same package.
; shortcut: helpers in other packages or in non-test files aren't followed, see brain/maps/blind-spots.md
(call_expression
  function: (identifier) @name) @call

(call_expression
  function: (selector_expression
    operand: (identifier) @suite
    field: (field_identifier) @name)) @call
