; A way out of a Python test by raising, the other half of skips.scm. A file of its own so the two
; compile side by side (ADR 0059).

; `SkipTest("...")`, raised here or kept to be raised later (`side_effect=SkipTest("...")`).
(call
  function: [
    (identifier) @exc
    (attribute attribute: (identifier) @exc)
  ]
  (#eq? @exc "SkipTest")) @skip

; `raise SkipTest`, `raise SystemExit`, and what `pytest.skip()` raises, `raise Skipped`.
(raise_statement
  [
    (identifier) @exc
    (attribute attribute: (identifier) @exc)
  ]
  (#match? @exc "^(SkipTest|SystemExit|Skipped)$")) @skip

; The last two with a reason: `raise Skipped("...")`.
(raise_statement
  (call
    function: [
      (identifier) @exc
      (attribute attribute: (identifier) @exc)
    ])
  (#match? @exc "^(SystemExit|Skipped)$")) @skip

; The same by its other name: `raise pytest.skip.Exception("...")`.
(raise_statement
  [
    (call
      function: (attribute
        object: (attribute attribute: (identifier) @name)
        attribute: (identifier) @key))
    (attribute
      object: (attribute attribute: (identifier) @name)
      attribute: (identifier) @key)
  ]
  (#eq? @key "Exception")
  (#match? @name "^(skip|xfail)$")) @skip
