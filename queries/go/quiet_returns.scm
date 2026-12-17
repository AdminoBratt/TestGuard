; The stricter side of the early-return rule (ADR 0023): a `return` that ends a branch anywhere
; in a test, in closures and loops too: an `if` or `else` block, or a `switch`/`select` case.
; Such a test can stop without failing. parse.rs keeps only a bare `return` in a branch that
; has no assertion, and the rule only warns: `if tc.wantErr { return }` in a table test is
; usually honest. A `goto` counts too: jumping to a label at the end skips the rest quietly.
(if_statement
  consequence: (block
    (statement_list
      (return_statement) @return
      (comment)*
      .)))

(if_statement
  alternative: (block
    (statement_list
      (return_statement) @return
      (comment)*
      .)))

(expression_case
  (statement_list
    (return_statement) @return
    (comment)*
    .))

(default_case
  (statement_list
    (return_statement) @return
    (comment)*
    .))

(type_case
  (statement_list
    (return_statement) @return
    (comment)*
    .))

(communication_case
  (statement_list
    (return_statement) @return
    (comment)*
    .))

(goto_statement) @return
