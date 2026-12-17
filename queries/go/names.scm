; The names a file gives to the things tests check with. parse.rs collects them so the
; assertion and skip queries only count calls on real test handles and testify objects.

; A parameter of type *testing.T, *testing.B, *testing.F or testing.TB, whatever its name.
(parameter_declaration
  name: (identifier) @handle
  type: [
    (pointer_type (qualified_type package: (package_identifier) @pkg name: (type_identifier) @type))
    (qualified_type package: (package_identifier) @pkg name: (type_identifier) @type)
  ]
  (#eq? @pkg "testing")
  (#match? @type "^(T|B|F|TB)$"))

; A variable of one of those types: `var h testing.TB = t`.
(var_spec
  name: (identifier) @handle
  type: [
    (pointer_type (qualified_type package: (package_identifier) @pkg name: (type_identifier) @type))
    (qualified_type package: (package_identifier) @pkg name: (type_identifier) @type)
  ]
  (#eq? @pkg "testing")
  (#match? @type "^(T|B|F|TB)$"))

; A struct field of one of those types: `struct { t *testing.T }`, `h.T.Errorf(...)`.
(field_declaration
  name: (field_identifier) @handle
  type: [
    (pointer_type (qualified_type package: (package_identifier) @pkg name: (type_identifier) @type))
    (qualified_type package: (package_identifier) @pkg name: (type_identifier) @type)
  ]
  (#eq? @pkg "testing")
  (#match? @type "^(T|B|F|TB)$"))

; A copy of a test handle: `tt := t` or `var tt = t`. parse.rs adds @copy if @original is a handle.
(short_var_declaration
  left: (expression_list . (identifier) @copy .)
  right: (expression_list . (identifier) @original .))

(var_spec
  name: (identifier) @copy
  value: (expression_list . (identifier) @original .))

; testify's assert or require imported under another name: `import a "github.com/stretchr/testify/assert"`.
(import_spec
  name: (package_identifier) @testify
  path: (interpreted_string_literal) @path
  (#match? @path "^\"github.com/stretchr/testify/(assert|require)\"$"))

; ... or dot-imported, so its functions are called bare: `Equal(t, want, got)`.
(import_spec
  name: (dot)
  path: (interpreted_string_literal) @dot_testify
  (#match? @dot_testify "^\"github.com/stretchr/testify/(assert|require)\"$"))

; `a := assert.New(t)`: `a` makes assertions too. parse.rs checks @maker is a testify name.
(short_var_declaration
  left: (expression_list (identifier) @object)
  right: (expression_list
    (call_expression
      function: (selector_expression
        operand: (identifier) @maker
        field: (field_identifier) @new)))
  (#eq? @new "New"))

; `type RefundSuite struct { suite.Suite }` (or `*suite.Suite`): a testify suite, whose
; Test* methods are tests.
(type_spec
  name: (type_identifier) @suite_type
  type: (struct_type
    (field_declaration_list
      (field_declaration
        type: [
          (qualified_type package: (package_identifier) @spkg name: (type_identifier) @stype)
          (pointer_type (qualified_type package: (package_identifier) @spkg name: (type_identifier) @stype))
        ])))
  (#eq? @spkg "suite")
  (#eq? @stype "Suite"))

; A method's receiver name, like `s` in `func (s *RefundSuite) needsDB()`: in a suite,
; s.T().Skip(), s.Equal(...) and s.needsDB() are what a test does through it.
(method_declaration
  receiver: (parameter_list
    (parameter_declaration
      name: (identifier) @receiver)))

; The file's package name, and its imports (with the name they're given, if any). They let
; testguard follow `testutil.NeedsDocker(t)` into the testutil folder.
(package_clause (package_identifier) @package)

(import_spec
  name: (package_identifier) @import_name
  path: (interpreted_string_literal) @import_path)

(import_spec
  !name
  path: (interpreted_string_literal) @import_path)
