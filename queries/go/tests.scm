; A Go test function: a top-level func named Test*, Benchmark*, Fuzz* or Example*,
; the names `go test` runs (TestXxx where Xxx does not start with a lowercase letter).
; shortcut: testify suite methods (func (s *Suite) TestX) are not matched, add a method_declaration pattern when the dataset shows them
(function_declaration
  name: (identifier) @name
  body: (block) @body
  (#match? @name "^(Test|Benchmark|Fuzz|Example)([^a-z].*)?$"))
