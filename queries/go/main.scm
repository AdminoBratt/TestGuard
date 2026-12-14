; What a TestMain does before running the tests.

; `m.Run()` with no arguments. parse.rs checks the receiver is TestMain's parameter.
(call_expression
  function: (selector_expression
    operand: (identifier) @receiver
    field: (field_identifier) @method)
  arguments: (argument_list) @args
  (#eq? @method "Run")) @run

; Ways out before m.Run(): any return, and os.Exit(0), which ends `go test` as passed.
; shortcut: os.Exit(code) with a variable isn't followed (honest code exits non-zero on setup errors), see brain/maps/blind-spots.md
(return_statement) @stop

(call_expression
  function: (selector_expression
    operand: (identifier) @os
    field: (field_identifier) @exit)
  arguments: (argument_list . (int_literal) @code .)
  (#eq? @os "os")
  (#eq? @exit "Exit")
  (#eq? @code "0")) @stop
