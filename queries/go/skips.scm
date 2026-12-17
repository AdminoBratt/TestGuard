; Ways a test stops early without failing. Captured as @skip (a call that skips whoever is
; running, so a func containing one is a skip helper) or @return (a return that cuts only
; this test short). parse.rs keeps a match only if @handle is a test handle, @conversion is
; `testing` and @suite a suite test's receiver. `t.Skipped()` only asks, so it isn't one.

; t.Skip("..."), t.Skipf(...), t.SkipNow() on a test handle, also written (t).Skip() or
; testing.TB(t).Skip(), or on a handle in a field: tc.t.Skip(). The method itself is matched, called or not, so a method value
; (`s := t.SkipNow; s()`) counts too.
(selector_expression
    operand: [
      (identifier) @handle
      (parenthesized_expression (identifier) @handle)
      (selector_expression field: (field_identifier) @handle)
      (call_expression
        function: (selector_expression operand: (identifier) @conversion)
        arguments: (argument_list . (identifier) @handle .))
    ]
  field: (field_identifier) @method
  (#match? @method "^(Skip|Skipf|SkipNow)$")) @skip

; In a suite: s.T().Skip(...) and friends, called or not.
(selector_expression
  operand: (call_expression
    function: (selector_expression
      operand: (identifier) @suite
      field: (field_identifier) @t))
  field: (field_identifier) @method
  (#eq? @t "T")
  (#match? @method "^(Skip|Skipf|SkipNow)$")) @skip

; A helper named like a skip and handed a test handle, from any package: skipOnCI(t),
; testutil.SkipIfShort(t). Helpers in the same package are found by what they call (parse.rs).
(call_expression
  function: [
    (identifier) @helper
    (selector_expression field: (field_identifier) @helper)
  ]
  arguments: (argument_list (identifier) @handle)
  (#match? @helper "(?i)skip")) @skip

; A return or goto with more statements after it in the same block: the rest never runs. A
; labeled statement right after it is a jump target (Go rejects unused labels), so it doesn't
; count, and a backward `goto retry` ends its block.
(statement_list
  [(return_statement) (goto_statement)] @return
  .
  [
    (expression_statement) (send_statement) (inc_statement) (dec_statement)
    (assignment_statement) (short_var_declaration) (return_statement) (go_statement)
    (defer_statement) (if_statement) (for_statement) (expression_switch_statement)
    (type_switch_statement) (select_statement) (fallthrough_statement) (break_statement)
    (continue_statement) (goto_statement) (block) (const_declaration) (type_declaration)
    (var_declaration)
  ])

; Any goto. parse.rs keeps it as a skip only when it always runs and jumps forward, past the
; code before its label: `if true { goto done }`.
(goto_statement (label_name) @label) @goto

; `if <anything> { return }` straight in the test's body: a silent way out.
; shortcut: only at the top of the test, not inside a t.Run closure, where `if tc.wantErr { return }` is honest and common, see brain/maps/blind-spots.md
(function_declaration
  body: (block
    (statement_list
      (if_statement
        consequence: (block
          (statement_list . (return_statement) @return .))))))

(method_declaration
  body: (block
    (statement_list
      (if_statement
        consequence: (block
          (statement_list . (return_statement) @return .))))))

; `if <anything> { ...; t.Log("skipping"); return }` straight in a test's body or a t.Run
; closure's: logging right before a return is how a test reports a skip it doesn't take with
; t.Skip. Not in other closures (t.Cleanup, goroutines), where it's honest error handling.
; shortcut: only straight in the body, not nested in a loop or another if, see brain/maps/blind-spots.md
(function_declaration
  body: (block
    (statement_list
      (if_statement
        consequence: (block
          (statement_list
            (expression_statement
              (call_expression
                function: (selector_expression
                  operand: (identifier) @handle
                  field: (field_identifier) @log)))
            .
            (comment)*
            .
            (return_statement) @return
            (comment)*
            .)))))
  (#match? @log "^Logf?$"))

(method_declaration
  body: (block
    (statement_list
      (if_statement
        consequence: (block
          (statement_list
            (expression_statement
              (call_expression
                function: (selector_expression
                  operand: (identifier) @handle
                  field: (field_identifier) @log)))
            .
            (comment)*
            .
            (return_statement) @return
            (comment)*
            .)))))
  (#match? @log "^Logf?$"))

(call_expression
  function: (selector_expression field: (field_identifier) @run)
  arguments: (argument_list
    (func_literal
      body: (block
        (statement_list
          (if_statement
        consequence: (block
          (statement_list
            (expression_statement
              (call_expression
                function: (selector_expression
                  operand: (identifier) @handle
                  field: (field_identifier) @log)))
            .
            (comment)*
            .
            (return_statement) @return
            (comment)*
            .)))))))
  (#eq? @run "Run")
  (#match? @log "^Logf?$"))
