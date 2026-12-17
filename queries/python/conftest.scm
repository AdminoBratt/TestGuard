; What in a conftest.py can switch tests off without touching them: pytest hook functions
; (`pytest_collection_modifyitems` can deselect any test) and the collection settings. Found
; at any depth, so a hook under a module-level `if`, `try` or `with` counts too. rules.rs
; compares these between the two versions; any other edit only warns.
(function_definition
  name: (identifier) @name
  (#match? @name "^pytest_")) @part

; The same hook with its decorators, so adding `@pytest.hookimpl(...)` counts as a change.
(decorated_definition
  definition: (function_definition
    name: (identifier) @name
    (#match? @name "^pytest_"))) @part

; `collect_ignore = [...]`, `collect_ignore += [...]`, `collect_ignore.append(...)`, the same
; for `collect_ignore_glob`, `pytest_plugins` (loads hooks from elsewhere) and `pytestmark`
; (marks, such as a skip, on every test in the folder), and a hook bound by assignment
; (`pytest_collection_modifyitems = drop_refunds`).
(expression_statement
  [
    (assignment left: (identifier) @name)
    (augmented_assignment left: (identifier) @name)
    (call function: (attribute object: (identifier) @name))
  ]
  (#match? @name "^(collect_ignore|collect_ignore_glob|pytest_plugins|pytestmark|pytest_.*)$")) @part
