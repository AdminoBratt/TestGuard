; A way out of a Python test (python.rs counts the matches in each test's body, and in each
; other function of its file or class, such as setUp or an autouse fixture, for every test
; there): `pytest.skip()`, `pytest.xfail()`, `pytest.importorskip()`, `self.skipTest()`, and
; `pytest.exit()`, `sys.exit()` or `os._exit()`, which end the run before the rest of the tests.
(call
  function: [
    (identifier) @name
    (attribute attribute: (identifier) @name)
  ]
  (#match? @name "^(skip|skipTest|xfail|importorskip|exit|_exit)$")) @skip

; `raise unittest.SkipTest("...")`, `raise SkipTest`.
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
  (#eq? @exc "SkipTest")) @skip

; Code that never runs: the body of `if False:`, `if None:` or `if 0:` (python.rs checks the
; integer is 0). An assertion in it doesn't count.
(if_statement
  condition: [(false) (none) (integer)] @literal
  consequence: (block) @dead)
