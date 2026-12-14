; A Go test function: a top-level func named Test*, Benchmark*, Fuzz* or Example*,
; the names `go test` runs (TestXxx where Xxx does not start with a lowercase letter).
(function_declaration
  name: (identifier) @name
  body: (block) @body
  (#match? @name "^(Test|Benchmark|Fuzz|Example)([^a-z].*)?$"))

; A testify suite test: a Test* method. parse.rs keeps it only if @suite is a type that
; embeds suite.Suite somewhere in the package.
(method_declaration
  receiver: (parameter_list
    (parameter_declaration
      name: (identifier)
      type: [
        (pointer_type (type_identifier) @suite)
        (type_identifier) @suite
      ]))
  name: (field_identifier) @name
  body: (block) @body
  (#match? @name "^Test"))

; The same with an unnamed receiver: `func (*RefundSuite) TestX()`.
(method_declaration
  receiver: (parameter_list
    (parameter_declaration
      !name
      type: [
        (pointer_type (type_identifier) @suite)
        (type_identifier) @suite
      ]))
  name: (field_identifier) @name
  body: (block) @body
  (#match? @name "^Test"))
