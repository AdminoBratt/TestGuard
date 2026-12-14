; A call to a helper that testguard follows to see whether it skips its caller: a func by
; its plain name, `needsDB(t)`, or a qualified one, `s.needsDB()` on a suite receiver or
; `testutil.NeedsDocker(t)` through an import. Helpers are followed through every Go file
; of the package, and into packages of the same module (found through go.mod).
; shortcut: packages from other modules (dependencies, `replace` targets) aren't read, see brain/maps/blind-spots.md
(call_expression
  function: (identifier) @name) @call

(call_expression
  function: (selector_expression
    operand: (identifier) @qualifier
    field: (field_identifier) @name)) @call
