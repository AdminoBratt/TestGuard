; A `<x>.Run()` call with no arguments. In TestMain, `m.Run()` on its *testing.M parameter
; is what runs the package's tests; parse.rs checks the receiver is that parameter.
(call_expression
  function: (selector_expression
    field: (field_identifier) @method)
  arguments: (argument_list)
  (#eq? @method "Run")) @run
