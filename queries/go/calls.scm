; A call to a function by its plain name, `name(...)`. parse.rs checks whether that
; function, defined in the same file, skips its caller.
; shortcut: only helpers in the same file are followed, not ones in other files of the package, read the whole package if the dataset shows misses
(call_expression
  function: (identifier) @name) @call
