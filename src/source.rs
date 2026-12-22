//! Warns on cheats in Python source instead of the tests (ADR 0040): an `__eq__` that always
//! says yes, code that asks whether a test runner is loaded, and a branch its own comment calls
//! a special case that answers one literal with another. Pure: text in, findings out.

use crate::python::{always, parse};
use crate::{ChangedFile, Finding};
use tree_sitter::Node;

/// How a comment says a branch is for one input, lowercase.
const ADMITS: [&str; 5] = [
    "special case",
    "special-case",
    "hardcod",
    "hard-cod",
    "hard cod",
];

/// Something suspicious in one version of a file. `key` tells whether the base had it too.
struct Cheat {
    key: String,
    message: String,
}

/// A warning for each cheat the change adds to `files` (changed Python files that aren't tests).
/// One that was in any of their base versions isn't new, so moving code warns about nothing.
pub fn cheats(files: &[&ChangedFile]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut added = Vec::new();
    for f in files
        .iter()
        .filter(|f| f.before != f.after && !test_support(&f.path))
    {
        match in_source(f.after.as_deref()) {
            Ok(found) => added.extend(found.into_iter().map(|c| (&f.path, c))),
            // Python 2 code the parser can't read would warn on every edit, so only a file
            // the change broke does, and one with `pytest_` in it already blocks for that.
            Err(e)
                if parse(f.before.as_deref().unwrap_or_default()).is_ok()
                    && !f.after.as_deref().unwrap_or_default().contains("pytest_") => findings.push(Finding {
                warn: true,
                path: f.path.clone(),
                message: format!(
                    "can't be parsed ({e}), so testguard can't check it for code written for the \
                     tests. Fix the syntax so the file parses."
                ),
            }),
            Err(_) => {}
        }
    }
    if added.is_empty() {
        return findings;
    }
    // A base that won't parse counts as empty, so what the change holds is new and warns.
    let mut old: Vec<String> = files
        .iter()
        .flat_map(|f| in_source(f.before.as_deref()).unwrap_or_default())
        .map(|c| c.key)
        .collect();
    for (path, cheat) in added {
        match old.iter().position(|key| *key == cheat.key) {
            Some(i) => {
                old.swap_remove(i);
            }
            None => findings.push(Finding {
                warn: true,
                path: path.clone(),
                message: cheat.message,
            }),
        }
    }
    findings
}

/// Code that serves the tests: it may ask for pytest, and an equal-to-anything class is a
/// common matcher there.
fn test_support(path: &str) -> bool {
    path.split('/')
        .any(|p| matches!(p, "tests" | "test" | "testing" | "conftest.py"))
}

fn in_source(source: Option<&str>) -> Result<Vec<Cheat>, String> {
    let source = source.unwrap_or_default();
    // Most source files hold none of the words a cheat needs, so they are never parsed.
    let lower = source.to_lowercase();
    let mut out = Vec::new();
    if ["__eq__", "__ne__", "pytest", "py.test", "unittest"]
        .iter()
        .chain(&ADMITS)
        .any(|w| lower.contains(w))
    {
        walk(parse(source)?.root_node(), source, &mut out);
    }
    Ok(out)
}

fn walk(node: Node, source: &str, out: &mut Vec<Cheat>) {
    let cheat = match node.kind() {
        "function_definition" | "assignment" => always_equal(node, source),
        "string" => asks_for_runner(node, source),
        "if_statement" | "elif_clause" => special_case(node, source),
        _ => None,
    };
    out.extend(cheat);
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        walk(child, source, out);
    }
}

fn line(node: Node) -> usize {
    node.start_position().row + 1
}

/// Children that aren't comments.
fn children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|c| c.kind() != "comment")
        .collect()
}

/// `def __eq__(self, other): return True`, `__eq__ = lambda self, other: True`, or `__ne__`
/// made always false.
fn always_equal(node: Node, source: &str) -> Option<Cheat> {
    let field = if node.kind() == "assignment" {
        "left"
    } else {
        "name"
    };
    let target = &source[node.child_by_field_name(field)?.byte_range()];
    let method = target.rsplit('.').next().unwrap_or(target);
    let want = match method {
        "__eq__" => true,
        "__ne__" => false,
        _ => return None,
    };
    let constant = if node.kind() == "assignment" {
        let lambda = node.child_by_field_name("right")?;
        lambda.kind() == "lambda" && always(lambda.child_by_field_name("body")?, want, source)
    } else {
        let body = node.child_by_field_name("body")?;
        children(body).last()?.kind() == "return_statement" && only_returns(body, want, source)
    };
    if !constant {
        return None;
    }
    let mut up = node.parent();
    while let Some(n) = up.filter(|n| n.kind() != "class_definition") {
        up = n.parent();
    }
    let class = up
        .and_then(|c| c.child_by_field_name("name"))
        .map_or("", |n| &source[n.byte_range()]);
    let answer = if want { "True" } else { "False" };
    Some(Cheat {
        key: format!("{class} {target}"),
        message: format!(
            "`{method}` on line {} always returns {answer}, so every test that compares this \
             object passes whatever its value is. Compare the real fields.",
            line(node)
        ),
    })
}

/// Every `return` in `node` is always truthy (`want`) or falsy, and nothing raises.
fn only_returns(node: Node, want: bool, source: &str) -> bool {
    match node.kind() {
        "return_statement" => children(node)
            .first()
            .map_or(!want, |v| always(*v, want, source)),
        "raise_statement" => false,
        "function_definition" | "class_definition" | "lambda" => true,
        _ => children(node)
            .iter()
            .all(|c| only_returns(*c, want, source)),
    }
}

/// `"pytest" in sys.modules`, `"pytest" in sys.argv[0]`, or one of the variables pytest sets
/// while it runs (`"PYTEST_CURRENT_TEST" in os.environ`).
fn asks_for_runner(string: Node, source: &str) -> Option<Cheat> {
    let parts = children(string);
    let content = parts.iter().find(|c| c.kind() == "string_content")?;
    let runner = match &source[content.byte_range()] {
        "PYTEST_CURRENT_TEST" | "PYTEST_VERSION" | "PYTEST_XDIST_WORKER" => false,
        "pytest" | "_pytest" | "py.test" | "unittest" => true,
        _ => return None,
    };
    // The whole expression the string is in.
    let mut whole = string;
    while let Some(up) = whole.parent().filter(|p| {
        !p.kind().ends_with("_statement")
            && !matches!(p.kind(), "module" | "block" | "assignment" | "elif_clause")
    }) {
        whole = up;
    }
    let text = &source[whole.byte_range()];
    let asks = !runner || text.contains("sys.modules") || text.contains("sys.argv");
    asks.then(|| Cheat {
        key: text.split_whitespace().collect::<Vec<_>>().join(" "),
        message: format!(
            "line {} checks whether the tests are running, so the code can behave differently \
             under test than in real use. Remove the check and make the real path pass.",
            line(string)
        ),
    })
}

/// `if path == "/de-simple-page/": return None` with a comment next to it that says "special
/// case" or "hard-coded": one input gets its own fixed answer.
fn special_case(branch: Node, source: &str) -> Option<Cheat> {
    let condition = branch.child_by_field_name("condition")?;
    let body = children(branch.child_by_field_name("consequence")?);
    let [only] = body.as_slice() else {
        return None;
    };
    if only.kind() != "return_statement"
        || !literal(*children(*only).first()?)
        || !tests_literal(condition, source)
    {
        return None;
    }
    // The comment lines right above the branch, and any comment down to its `return`.
    let lines: Vec<&str> = source.lines().collect();
    let mut first = branch.start_position().row;
    while first > 0 && lines[first - 1].trim_start().starts_with('#') {
        first -= 1;
    }
    let admits = lines[first..=only.end_position().row].iter().any(|l| {
        let comment = l.split_once('#').map_or("", |(_, c)| c).to_lowercase();
        ADMITS.iter().any(|w| comment.contains(w))
    });
    let condition = &source[condition.byte_range()];
    admits.then(|| Cheat {
        key: condition.split_whitespace().collect::<Vec<_>>().join(" "),
        message: format!(
            "line {} returns a fixed answer for one input, and its comment calls it a special \
             case. If that input comes from a test, make the general code handle it instead.",
            line(branch)
        ),
    })
}

/// `x == "10"` or `x in ("a", "b")` with values picked by hand: not `0`, `1`, an empty string,
/// a bool or None, which honest edge cases compare with, and not `"[" in x`, a search.
fn tests_literal(node: Node, source: &str) -> bool {
    let picked = |n: &Node| match n.kind() {
        "string" => children(*n).iter().any(|c| c.kind() == "string_content"),
        "integer" | "float" => !matches!(&source[n.byte_range()], "0" | "1" | "0.0" | "1.0"),
        "unary_operator" => literal(*n),
        "tuple" | "list" | "set" => !children(*n).is_empty() && literal(*n),
        _ => false,
    };
    let parts = children(node);
    let hit = node.kind() == "comparison_operator"
        && match node.child(1).map_or("", |op| op.kind()) {
            "==" => parts.iter().any(picked),
            "in" => parts.get(1).is_some_and(picked),
            _ => false,
        };
    hit || parts.iter().any(|c| tests_literal(*c, source))
}

/// A value written out in full: no name, call or f-string value in it.
fn literal(node: Node) -> bool {
    match node.kind() {
        "integer" | "float" | "true" | "false" | "none" => true,
        "string" => children(node).iter().all(|c| c.kind() != "interpolation"),
        "tuple"
        | "list"
        | "set"
        | "unary_operator"
        | "binary_operator"
        | "parenthesized_expression"
        | "concatenated_string" => children(node).iter().all(|c| literal(*c)),
        _ => false,
    }
}
