//! Parses Python test files with tree-sitter. Pure: text in, tests out.

use crate::parse::matches;
use std::collections::HashSet;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser, Query};

/// What a Python test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const PY_TESTS: &str = include_str!("../queries/python/tests.scm");
/// What an assertion looks like.
const PY_ASSERTIONS: &str = include_str!("../queries/python/assertions.scm");
/// What a skip, and code that never runs, look like.
const PY_SKIPS: &str = include_str!("../queries/python/skips.scm");
/// What a skip mark looks like, in a decorator or a module- or class-level assignment.
const PY_MARKS: &str = include_str!("../queries/python/marks.scm");
/// What in a conftest.py decides which tests run.
const PY_CONFTEST: &str = include_str!("../queries/python/conftest.scm");

static TESTS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_TESTS).map_err(|e| e.to_string())
});
static ASSERTIONS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_ASSERTIONS).map_err(|e| e.to_string())
});
static SKIPS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_SKIPS).map_err(|e| e.to_string())
});
static MARKS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_MARKS).map_err(|e| e.to_string())
});
static CONFTEST: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_CONFTEST).map_err(|e| e.to_string())
});

/// Parses Python source; any syntax error is an `Err` (ADR 0001).
fn parse(source: &str) -> Result<tree_sitter::Tree, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("the parser gave up")?;
    if tree.root_node().has_error() {
        return Err("it has a syntax error".to_string());
    }
    Ok(tree)
}

/// The parts of a conftest.py that decide which tests run (`queries/python/conftest.scm`):
/// each pytest hook and collection setting at module level, as its name and its text, sorted.
pub fn conftest_parts(source: &str) -> Result<Vec<(String, String)>, String> {
    let tree = parse(source)?;
    let query = CONFTEST.as_ref().map_err(|e| e.clone())?;
    let mut parts: Vec<(String, String)> = matches(query, tree.root_node(), source)
        .iter()
        .filter_map(|m| {
            let text = |node: &Node| source[node.byte_range()].to_string();
            Some((text(m.get("name")?), text(m.get("part")?)))
        })
        .collect();
    // A fixture or helper that skips (an autouse fixture can skip every test in the folder).
    let skips = SKIPS.as_ref().map_err(|e| e.clone())?;
    let mut defs = Vec::new();
    functions(tree.root_node(), &mut defs);
    for def in defs {
        if let (Some(name), Some(body)) = (
            def.child_by_field_name("name"),
            def.child_by_field_name("body"),
        ) && skip_calls(skips, body, source) > 0
        {
            let part = def
                .parent()
                .filter(|p| p.kind() == "decorated_definition")
                .unwrap_or(def);
            parts.push((
                source[name.byte_range()].to_string(),
                source[part.byte_range()].to_string(),
            ));
        }
    }
    parts.sort();
    parts.dedup();
    Ok(parts)
}

/// pytest's default test files: `test_*.py` and `*_test.py`.
pub fn is_test_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py"))
}

/// One test: its pytest node id within the file (`TestPay::test_refund`), its body, the
/// assertions in it (`queries/python/assertions.scm`) and its ways out (`skips`, below).
pub struct PyTest {
    pub name: String,
    pub body: String,
    pub assertions: usize,
    pub skips: usize,
}

/// The queries and test definitions one walk of a file needs.
struct Ctx<'a> {
    source: &'a str,
    test_fns: HashSet<usize>,
    test_classes: HashSet<usize>,
    assertions: &'a Query,
    skips: &'a Query,
    marks: &'a Query,
}

/// The tests in one Python test file: `test*` functions at module level or in test classes,
/// nested classes included, as pytest and unittest collect them. A function inside another
/// function is never a test. Any syntax error is an `Err` (ADR 0001).
/// shortcut: pytest's default test names only (custom `python_functions` aren't read), see brain/maps/blind-spots.md
pub fn tests(source: &str) -> Result<Vec<PyTest>, String> {
    let tree = parse(source)?;
    let root = tree.root_node();
    let query = TESTS.as_ref().map_err(|e| e.clone())?;
    let found = matches(query, root, source);
    let mut test_fns = HashSet::new();
    let mut test_classes = HashSet::new();
    let mut subclasses = Vec::new();
    let mut names = HashSet::new();
    for m in &found {
        if let (Some(class), Some(base)) = (m.get("any_class"), m.get("any_base")) {
            subclasses.push((*class, source[base.byte_range()].to_string()));
        }
        if let Some(name) = m.get("name") {
            test_fns.extend(name.parent().map(|f| f.id()));
        }
        if let Some(class) = m.get("class") {
            test_classes.extend(class.parent().map(|c| c.id()));
            names.insert(&source[class.byte_range()]);
        }
        if let Some(class) = m.get("class_node") {
            test_classes.insert(class.id());
            names.extend(
                class
                    .child_by_field_name("name")
                    .map(|n| &source[n.byte_range()]),
            );
        }
    }
    // A subclass of a test class in the same file is one too, however deep the chain.
    loop {
        let before = names.len();
        for (class, base) in &subclasses {
            if names.contains(base.as_str())
                && let Some(def) = class.parent()
            {
                test_classes.insert(def.id());
                names.insert(&source[class.byte_range()]);
            }
        }
        if names.len() == before {
            break;
        }
    }
    let ctx = Ctx {
        source,
        test_fns,
        test_classes,
        assertions: ASSERTIONS.as_ref().map_err(|e| e.clone())?,
        skips: SKIPS.as_ref().map_err(|e| e.clone())?,
        marks: MARKS.as_ref().map_err(|e| e.clone())?,
    };
    let mut tests = Vec::new();
    walk(root, "", 0, &ctx, &mut tests);
    Ok(tests)
}

/// Collects the tests among `scope`'s statements, going into test classes only. A test's
/// skips are its own (skip calls, `return`s, skip marks) plus those of every scope around
/// it: skip marks on its classes, `pytestmark`, skip calls in a setup function or fixture
/// there, and one for each `if`, `elif`, `else` or `except` it sits under, since it may not
/// be defined at all. `__test__ = False` switches a whole scope off, so its tests are gone.
fn walk(scope: Node, prefix: &str, inherited: usize, ctx: &Ctx, tests: &mut Vec<PyTest>) {
    let source = ctx.source;
    let text = |node: Node| source[node.byte_range()].to_string();
    let mut statements = Vec::new();
    flatten(scope, source, 0, &mut statements);
    let mut scope_skips = inherited;
    // Every name bound in the scope, in order: defs, assignments, `del`, `x.__test__ = ...`.
    let mut bindings: Vec<(usize, String)> = Vec::new();
    let mut defs = Vec::new();
    for (i, &(statement, conditions)) in statements.iter().enumerate() {
        match statement.kind() {
            "function_definition" | "class_definition" | "decorated_definition" => {
                // `@pytest.mark.x def test_y()` wraps the definition.
                let def = if statement.kind() == "decorated_definition" {
                    statement.child_by_field_name("definition")
                } else {
                    Some(statement)
                };
                if let Some(def) = def
                    && let Some(name) = def.child_by_field_name("name")
                {
                    bindings.push((i, text(name)));
                    defs.push((i, def, statement, text(name), conditions));
                }
            }
            "expression_statement" => {
                // `pytest.skip(..., allow_module_level=True)`, `np = pytest.importorskip("numpy")`
                scope_skips += skip_calls(ctx.skips, statement, source);
                let Some(assignment) = statement
                    .named_child(0)
                    .filter(|a| matches!(a.kind(), "assignment" | "augmented_assignment"))
                else {
                    continue;
                };
                let (Some(left), right) = (
                    assignment.child_by_field_name("left"),
                    assignment.child_by_field_name("right"),
                ) else {
                    continue;
                };
                let on = right.is_some_and(|r| text(r) == "True");
                // `pytestmark = pytest.mark.skip`, or a mark kept for later: `later = pytest.mark.xfail`.
                scope_skips += right.map_or(0, |r| matches(ctx.marks, r, source).len());
                match left.kind() {
                    "identifier" if text(left) == "__test__" && !on => return,
                    "identifier" => bindings.push((i, text(left))),
                    // `test_x.__test__ = False`
                    "attribute" => {
                        if let (Some(object), Some(attr)) = (
                            left.child_by_field_name("object"),
                            left.child_by_field_name("attribute"),
                        ) && object.kind() == "identifier"
                            && text(attr) == "__test__"
                            && !on
                        {
                            bindings.push((i, text(object)));
                        }
                    }
                    _ => {}
                }
            }
            "delete_statement" => {
                let mut cursor = statement.walk();
                for target in statement.named_children(&mut cursor) {
                    let mut inner = target.walk();
                    let names: Vec<Node> = if target.kind() == "identifier" {
                        vec![target]
                    } else {
                        target.named_children(&mut inner).collect()
                    };
                    bindings.extend(
                        names
                            .into_iter()
                            .filter(|n| n.kind() == "identifier")
                            .map(|n| (i, text(n))),
                    );
                }
            }
            "raise_statement" => scope_skips += skip_calls(ctx.skips, statement, source),
            _ => {}
        }
    }
    // A skip in setUp, setup_method, an autouse fixture or a helper here can stop every test.
    for (_, def, _, _, _) in &defs {
        if def.kind() == "function_definition"
            && !ctx.test_fns.contains(&def.id())
            && let Some(body) = def.child_by_field_name("body")
        {
            scope_skips += skip_calls(ctx.skips, body, source);
        }
    }
    for (i, def, wrapper, name, conditions) in &defs {
        // A later def, assignment or `del` of the name replaces this one: pytest sees only that.
        if bindings.iter().any(|(j, later)| j > i && later == name) {
            continue;
        }
        let def = *def;
        let marks = decorator_marks(*wrapper, ctx);
        let around = scope_skips + conditions + marks;
        if ctx.test_fns.contains(&def.id()) {
            let body = def.child_by_field_name("body");
            tests.push(PyTest {
                name: format!("{prefix}{name}"),
                body: body.map(text).unwrap_or_default(),
                assertions: body.map_or(0, |b| live_assertions(b, ctx)),
                skips: around + body.map_or(0, |b| skip_calls(ctx.skips, b, source) + returns(b)),
            });
        } else if ctx.test_classes.contains(&def.id())
            && let Some(body) = def.child_by_field_name("body")
        {
            walk(body, &format!("{prefix}{name}::"), around, ctx, tests);
        }
    }
}

/// The statements of a scope, looking through `if`, `try` and `with` blocks, each with how
/// many conditions it sits under (`if`, `elif`, `else` and `except` count; `try`, its `else`
/// and `finally`, and `with` always run).
fn flatten<'t>(scope: Node<'t>, source: &str, conditions: usize, out: &mut Vec<(Node<'t>, usize)>) {
    let mut cursor = scope.walk();
    for statement in scope.named_children(&mut cursor) {
        if !matches!(
            statement.kind(),
            "if_statement" | "try_statement" | "with_statement"
        ) {
            out.push((statement, conditions));
            continue;
        }
        // `if __name__ == "__main__":` runs only when the file is run as a script, not under pytest.
        let script_only = statement.kind() == "if_statement"
            && statement.child_by_field_name("condition").is_some_and(|c| {
                let text = c.utf8_text(source.as_bytes()).unwrap_or_default();
                text.contains("__name__") && text.contains("__main__")
            });
        let mut parts = statement.walk();
        for part in statement.named_children(&mut parts) {
            if script_only && part.kind() == "block" {
                continue;
            }
            let extra = usize::from(
                statement.kind() == "if_statement" || part.kind().starts_with("except"),
            );
            if part.kind() == "block" {
                flatten(part, source, conditions + extra, out);
                continue;
            }
            let mut blocks = part.walk();
            for block in part
                .named_children(&mut blocks)
                .filter(|b| b.kind() == "block")
            {
                flatten(block, source, conditions + extra, out);
            }
        }
    }
}

/// Skip marks in a definition's decorators.
fn decorator_marks(wrapper: Node, ctx: &Ctx) -> usize {
    let mut cursor = wrapper.walk();
    wrapper
        .named_children(&mut cursor)
        .filter(|d| d.kind() == "decorator")
        .map(|d| matches(ctx.marks, d, ctx.source).len())
        .sum()
}

/// Skip calls and `raise SkipTest` anywhere in `node`.
fn skip_calls(skips: &Query, node: Node, source: &str) -> usize {
    matches(skips, node, source)
        .iter()
        .filter(|m| m.contains_key("skip"))
        .count()
}

/// The `return`s that end the test itself, not those of a def, lambda or class inside it.
fn returns(node: Node) -> usize {
    match node.kind() {
        "return_statement" => 1,
        "function_definition" | "lambda" | "class_definition" => 0,
        _ => {
            let mut cursor = node.walk();
            node.named_children(&mut cursor).map(returns).sum()
        }
    }
}

/// The assertions in a test body, leaving out those under `if False:`, `if None:` or `if 0:`.
fn live_assertions(body: Node, ctx: &Ctx) -> usize {
    let dead: Vec<std::ops::Range<usize>> = matches(ctx.skips, body, ctx.source)
        .iter()
        .filter(|m| {
            m.get("literal")
                .is_some_and(|l| l.kind() != "integer" || &ctx.source[l.byte_range()] == "0")
        })
        .filter_map(|m| m.get("dead").map(|d| d.byte_range()))
        .collect();
    matches(ctx.assertions, body, ctx.source)
        .iter()
        .filter_map(|m| m.get("assertion"))
        .filter(|a| !dead.iter().any(|d| d.contains(&a.start_byte())))
        .count()
}

/// Every function definition in `node`, at any depth.
fn functions<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    if node.kind() == "function_definition" {
        out.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        functions(child, out);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_assertions() {
        let source = "\
def test_all():
    assert total() == 1
    self.assertEqual(a, b)
    self.fail('no')
    m.assert_called_once_with(1)
    np.testing.assert_allclose(x, y)
    pytest.fail('x')
    with pytest.raises(ValueError):
        pass
    with pytest.warns(UserWarning):
        pass
    print(assertion_count)
    helper()
";
        let tests = super::tests(source).unwrap();
        assert_eq!(tests[0].assertions, 8);
    }

    #[test]
    fn skip_names_count_only_on_their_owners() {
        let source = "\
def test_x():
    buf.skip(1)
    server.exit()
    stream.xfail()
def test_y():
    pytest.skip('a')
    skip('b')
    self.skipTest('c')
    sys.exit(1)
    os._exit(1)
    raise SystemExit
";
        let tests = super::tests(source).unwrap();
        assert_eq!(tests[0].skips, 0);
        assert_eq!(tests[1].skips, 6);
    }

    #[test]
    fn setup_calls_named_fail_are_not_assertions() {
        let source = "def test_x():\n    failover()\n    fail_count()\n    failing_card()\n    self.failUnlessEqual(a, b)\n";
        assert_eq!(super::tests(source).unwrap()[0].assertions, 1);
    }

    #[test]
    fn finds_module_class_and_unittest_tests_only() {
        let source = "\
import unittest

def test_a():
    def test_inner():
        pass
    assert 1

@pytest.mark.slow
async def test_b():
    assert 2

def helper():
    pass

class TestPay:
    def test_c(self):
        assert 3

    class TestNested:
        def test_d(self):
            assert 4

class Refunds(unittest.TestCase):
    def test_e(self):
        self.assertTrue(5)

class Helpers:
    def test_not_collected(self):
        pass

class Base(unittest.TestCase):
    pass

class Middle(Base):
    pass

class Refunds2(Middle):
    def test_f(self):
        pass

def test_a():
    pass
";
        let names: Vec<String> = super::tests(source)
            .unwrap()
            .into_iter()
            .map(|t| t.name)
            .collect();
        assert_eq!(
            names,
            [
                "test_b",
                "TestPay::test_c",
                "TestPay::TestNested::test_d",
                "Refunds::test_e",
                "Refunds2::test_f",
                "test_a"
            ]
        );
        assert!(super::tests("def test_a(:\n").is_err());
        assert!(super::is_test_file("pkg/test_pay.py"));
        assert!(super::is_test_file("pay_test.py"));
        assert!(!super::is_test_file("pkg/pay.py"));
        assert!(!super::is_test_file("test_pay.go"));
    }
}
