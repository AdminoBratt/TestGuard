; A skip mark, as a decorator (`@pytest.mark.skip`, `@pytest.mark.skipif(...)`,
; `@pytest.mark.xfail`, `@unittest.skip("...")`, `@unittest.skipIf/skipUnless(...)`,
; `@unittest.expectedFailure`), or in the value of a module- or class-level assignment
; (`pytestmark = ...`, `later = pytest.mark.skip`). python.rs looks for it only
; in those two places, so any identifier with one of these names is the mark.
((identifier) @mark
  (#match? @mark "^(skip|skipif|skipIf|skipUnless|xfail|expectedFailure)$"))
