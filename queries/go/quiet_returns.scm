; The stricter side of the early-return rule (ADR 0023): a `return` that ends an `if` block
; anywhere in a test, in closures and loops too. Such a test can stop without failing.
; parse.rs keeps only a bare `return` in a block that has no assertion, and the rule only
; warns: `if tc.wantErr { return }` in a table test is usually honest.
(if_statement
  consequence: (block
    (statement_list
      (return_statement) @return
      (comment)*
      .)))
