; A pytest or unittest test: a function or method named test*. python.rs keeps it only at
; module level or inside test classes (below), never nested in another function.
(function_definition
  name: (identifier) @name
  body: (block) @body
  (#match? @name "^test"))

; A test class: pytest collects classes named Test*, unittest any subclass of a *TestCase
; (`unittest.TestCase`, `TestCase`, `IsolatedAsyncioTestCase`, a project's own `BaseTestCase`).
((class_definition
  name: (identifier) @class)
  (#match? @class "^Test"))

(class_definition
  superclasses: (argument_list
    [
      (identifier) @base
      (attribute attribute: (identifier) @base)
    ])
  (#match? @base "TestCase$")) @class_node
