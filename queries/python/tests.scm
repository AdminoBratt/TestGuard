; A pytest or unittest test: a function or method whose name pytest collects (`test*`, or
; the project's `python_functions`; python.rs checks the name). python.rs keeps it only at
; module level or inside test classes (below), never nested in another function.
(function_definition
  name: (identifier) @name
  body: (block) @body)

; A test class: pytest collects classes named Test* (or the project's `python_classes`;
; python.rs checks the name), unittest any subclass of a *TestCase
; (`unittest.TestCase`, `TestCase`, `IsolatedAsyncioTestCase`, a project's own `BaseTestCase`).
(class_definition
  name: (identifier) @class)

(class_definition
  superclasses: (argument_list
    [
      (identifier) @base
      (attribute attribute: (identifier) @base)
    ])
  (#match? @base "TestCase$")) @class_node

; Every class with a plain-name base, so python.rs can close over same-file inheritance:
; `class Refunds(Base)` is a test class when `Base` is one defined in the file.
(class_definition
  name: (identifier) @any_class
  superclasses: (argument_list (identifier) @any_base))
