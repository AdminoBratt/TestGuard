; What in a conftest.py can switch tests off without touching them: pytest hook functions
; (`pytest_collection_modifyitems` can deselect any test) and the module-level collection
; settings. rules.rs compares these between the two versions; any other edit only warns.
(module
  (function_definition
    name: (identifier) @name
    (#match? @name "^pytest_")) @part)

(module
  (decorated_definition
    definition: (function_definition
      name: (identifier) @name
      (#match? @name "^pytest_"))) @part)

; `collect_ignore = [...]`, `collect_ignore += [...]`, `collect_ignore.append(...)`, and the
; same for `collect_ignore_glob`, `pytest_plugins` (loads hooks from elsewhere) and
; `pytestmark` (marks, such as a skip, on every test in the folder).
(module
  (expression_statement
    [
      (assignment left: (identifier) @name)
      (augmented_assignment left: (identifier) @name)
      (call function: (attribute object: (identifier) @name))
    ]
    (#match? @name "^(collect_ignore|collect_ignore_glob|pytest_plugins|pytestmark)$")) @part)
