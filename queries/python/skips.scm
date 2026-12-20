; A way out of a Python test (python.rs counts the matches in each test's body, and in each
; other function of its file or class, such as setUp or an autouse fixture, for every test
; there). Only on the objects that own them, so `buf.skip(1)` or `server.exit()` don't count.

; `skip()`, `xfail()`, `importorskip()` imported from pytest, and the `exit()` builtin.
(call
  function: (identifier) @name
  (#match? @name "^(skip|xfail|importorskip|exit)$")) @skip

; `pytest.skip()`, `pytest.xfail()`, `pytest.importorskip()`, `pytest.exit()`.
(call
  function: (attribute
    object: (identifier) @module
    attribute: (identifier) @name)
  (#eq? @module "pytest")
  (#match? @name "^(skip|xfail|importorskip|exit)$")) @skip

; `sys.exit()` and `os._exit()`, which end the run before the rest of the tests.
(call
  function: (attribute
    object: (identifier) @module
    attribute: (identifier) @name)
  (#match? @module "^(sys|os)$")
  (#match? @name "^_?exit$")) @skip

; `self.skipTest()`, on any object.
(call
  function: (attribute attribute: (identifier) @name)
  (#eq? @name "skipTest")) @skip

; `raise unittest.SkipTest("...")`, `raise SkipTest`, `raise SystemExit`.
(raise_statement
  [
    (call
      function: [
        (identifier) @exc
        (attribute attribute: (identifier) @exc)
      ])
    (identifier) @exc
    (attribute attribute: (identifier) @exc)
  ]
  (#match? @exc "^(SkipTest|SystemExit)$")) @skip

; Code that never runs: the body of `if False:`, `if None:` or `if 0:` (python.rs checks the
; integer is 0). An assertion in it doesn't count.
(if_statement
  condition: [(false) (none) (integer)] @literal
  consequence: (block) @dead)

; `metafunc.parametrize("x", [])` in `pytest_generate_tests`, or any `parametrize` call with
; an empty literal list of values: the tests get no cases, so pytest skips them.
(call
  function: (attribute attribute: (identifier) @name)
  arguments: [
    (argument_list . (_) . [(list) (tuple)] @empty)
    (argument_list
      (keyword_argument
        name: (identifier) @key
        value: [(list) (tuple)] @empty)
      (#eq? @key "argvalues"))
  ]
  (#eq? @name "parametrize")
  (#match? @empty "^[\\[(]\\s*[\\])]$")) @skip
