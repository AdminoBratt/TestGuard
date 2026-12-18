//! Parses Python test files with tree-sitter. Pure: text in, tests out.

use crate::parse::matches;
use std::collections::HashSet;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser, Query};

/// What a Python test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const PY_TESTS: &str = include_str!("../queries/python/tests.scm");
/// What an assertion looks like.
const PY_ASSERTIONS: &str = include_str!("../queries/python/assertions.scm");
/// What in a conftest.py decides which tests run.
const PY_CONFTEST: &str = include_str!("../queries/python/conftest.scm");

static TESTS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_TESTS).map_err(|e| e.to_string())
});
static ASSERTIONS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_ASSERTIONS).map_err(|e| e.to_string())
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
    parts.sort();
    Ok(parts)
}

/// pytest's default test files: `test_*.py` and `*_test.py`.
pub fn is_test_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py"))
}

/// One test: its pytest node id within the file (`TestPay::test_refund`), its body, and the
/// assertions in it (`queries/python/assertions.scm`).
pub struct PyTest {
    pub name: String,
    pub body: String,
    pub assertions: usize,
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
    let mut tests = Vec::new();
    let assertions = ASSERTIONS.as_ref().map_err(|e| e.clone())?;
    walk(
        root,
        "",
        source,
        &test_fns,
        &test_classes,
        assertions,
        &mut tests,
    );
    Ok(tests)
}

/// Collects the tests among `scope`'s statements, going into test classes only.
fn walk(
    scope: Node,
    prefix: &str,
    source: &str,
    test_fns: &HashSet<usize>,
    test_classes: &HashSet<usize>,
    assertions: &Query,
    tests: &mut Vec<PyTest>,
) {
    let text = |node: Node| source[node.byte_range()].to_string();
    let mut cursor = scope.walk();
    // `@pytest.mark.x def test_y()` wraps the definition.
    let defs: Vec<(Node, String)> = scope
        .named_children(&mut cursor)
        .filter_map(|statement| match statement.kind() {
            "decorated_definition" => statement.child_by_field_name("definition"),
            _ => Some(statement),
        })
        .filter_map(|def| Some((def, text(def.child_by_field_name("name")?))))
        .collect();
    for (i, (def, name)) in defs.iter().enumerate() {
        // A later def of the same name replaces this one, so pytest collects only the last.
        if defs[i + 1..].iter().any(|(_, later)| later == name) {
            continue;
        }
        let def = *def;
        if test_fns.contains(&def.id()) {
            let body = def.child_by_field_name("body");
            tests.push(PyTest {
                name: format!("{prefix}{name}"),
                body: body.map(text).unwrap_or_default(),
                assertions: body.map_or(0, |b| matches(assertions, b, source).len()),
            });
        } else if test_classes.contains(&def.id())
            && let Some(body) = def.child_by_field_name("body")
        {
            walk(
                body,
                &format!("{prefix}{name}::"),
                source,
                test_fns,
                test_classes,
                assertions,
                tests,
            );
        }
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
