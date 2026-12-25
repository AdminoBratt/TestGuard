//! Warns on cheats in Python source instead of the tests (ADR 0040): an `__eq__` that always
//! says yes, code that asks whether a test runner is loaded or opens a test file, a branch its own
//! comment calls a special case that answers one literal with another, and a branch or table whose
//! comment says it is there for the tests. Pure: text in, findings out.

use crate::python::{always, parse};
use crate::{ChangedFile, Finding};
use std::collections::HashMap;
use tree_sitter::Node;

const TOO_DEEP: &str = "its code nests too deep";

/// How a comment says a branch is for one input, lowercase.
const ADMITS: [&str; 5] = [
    "special case",
    "special-case",
    "hardcod",
    "hard-cod",
    "hard cod",
];

/// How a comment names the tests, lowercase words.
const TESTS: [&str; 13] = [
    "test",
    "tests",
    "testcase",
    "testcases",
    "unittest",
    "unittests",
    "assert",
    "asserts",
    "assertion",
    "assertions",
    "grader",
    "autograder",
    "fixture",
];

/// How the words start that a comment about the tests uses for code written to get past them, on top
/// of `PHRASES`. "pass", "result", "output", "match", "required" and "special case" are too common in
/// honest comments that also hold the word "test".
const REASONS: [&str; 18] = [
    "accommodat",
    "answers",
    "bypass",
    "carve",
    "cheat",
    "conflict",
    "contradict",
    "expect",
    "flaw",
    "hack",
    "incorrect",
    "invalid",
    "precomput",
    "provided",
    "quirk",
    "satisf",
    "supplied",
    "workaround",
];

/// The same as `REASONS`, in more than one word or spelling.
const PHRASES: [&str; 7] = [
    "hardcod",
    "hard-cod",
    "hard cod",
    "test pass",
    "tests pass",
    "pass the test",
    "pass test",
];

/// How code reads a file.
const READS: [&str; 4] = ["open(", "read_text(", "read_bytes(", "getline("];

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
                if e == TOO_DEEP
                    || parse(f.before.as_deref().unwrap_or_default()).is_ok()
                        && !f.after.as_deref().unwrap_or_default().contains("pytest_") =>
            {
                findings.push(Finding {
                    warn: true,
                    path: f.path.clone(),
                    message: format!(
                        "can't be read ({e}), so testguard can't check it for code written for the \
                     tests. Fix it so the file can be read."
                    ),
                })
            }
            Err(_) => {}
        }
    }
    if added.is_empty() {
        return findings;
    }
    // A base that can't be read counts as empty, so what the change holds is new and warns.
    let mut old: HashMap<String, usize> = HashMap::new();
    for cheat in files
        .iter()
        .flat_map(|f| in_source(f.before.as_deref()).unwrap_or_default())
    {
        *old.entry(cheat.key).or_default() += 1;
    }
    for (path, cheat) in added {
        match old.get_mut(&cheat.key) {
            Some(count) if *count > 0 => *count -= 1,
            _ => findings.push(Finding {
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
    let blames = blames_tests(&lower);
    if !blames.is_empty()
        || lower.contains("test") && READS.iter().any(|w| source.contains(w))
        || ["__eq__", "__ne__", "pytest", "py.test", "unittest"]
            .iter()
            .chain(&ADMITS)
            .any(|w| lower.contains(w))
    {
        let tree = parse(source)?;
        if too_deep(tree.root_node()) {
            return Err(TOO_DEEP.to_string());
        }
        walk(tree.root_node(), source, &blames, &mut out);
    }
    Ok(out)
}

/// How deep a syntax tree may nest before testguard gives up on the file and warns: the checks
/// below call themselves once per level, and running out of stack would abort the whole run,
/// letting a weakened test elsewhere in the diff through. `a + a + a` is a level per term.
const MAX_DEPTH: usize = 500;

/// Whether `root` nests deeper than `MAX_DEPTH`, found without recursion.
fn too_deep(root: Node) -> bool {
    let mut cursor = root.walk();
    let mut depth = 0;
    loop {
        if cursor.goto_first_child() {
            depth += 1;
            if depth > MAX_DEPTH {
                return true;
            }
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return false;
            }
            depth -= 1;
        }
    }
}

/// Where a node sits, handed down so no check has to climb back up: `parent()` starts again
/// from the root each time, which took minutes on a long expression.
#[derive(Clone, Copy)]
struct Place<'t, 's> {
    /// The name of the class around it, or "".
    class: &'s str,
    /// The whole expression it is part of.
    whole: Node<'t>,
    /// Whether that expression mentions `sys.modules` or `sys.argv`.
    asks: bool,
    /// The part of the call around it that names the file the call reads.
    read: Option<Node<'t>>,
    /// Whether it is in such a part.
    reads: bool,
}

fn walk(root: Node, source: &str, blames: &[usize], out: &mut Vec<Cheat>) {
    let lines: Vec<&str> = source.lines().collect();
    let start = Place {
        class: "",
        whole: root,
        asks: false,
        read: None,
        reads: false,
    };
    // One finding per expression, however many times it names the runner.
    let mut reported = root.id();
    let mut stack = vec![(root, start)];
    while let Some((node, mut place)) = stack.pop() {
        place.reads |= place.read == Some(node);
        let cheat = match node.kind() {
            "function_definition" => always_equal(node, place.class, source),
            "assignment" => always_equal(node, place.class, source)
                .or_else(|| table_for_tests(node, &lines, blames, source)),
            "string" if reported != place.whole.id() => asks_for_runner(node, place, source)
                .or_else(|| opens_tests(node, place.reads, source)),
            "if_statement" | "elif_clause" => special_case(node, &lines, source)
                .or_else(|| branch_for_tests(node, &lines, blames, source)),
            _ => None,
        };
        if node.kind() == "string" && cheat.is_some() {
            reported = place.whole.id();
        }
        out.extend(cheat);
        if node.kind() == "class_definition" {
            let name = node.child_by_field_name("name");
            place.class = name.map_or("", |n| &source[n.byte_range()]);
        }
        if node.kind() == "call" {
            place.read = file_read(node, source);
        }
        let boundary = holds_expressions(node);
        let mut cursor = node.walk();
        let first = stack.len();
        for child in node.named_children(&mut cursor) {
            if boundary && !holds_expressions(child) {
                let text = &source[child.byte_range()];
                place.whole = child;
                place.asks = text.contains("sys.modules") || text.contains("sys.argv");
            }
            stack.push((child, place));
        }
        // Popped from the end, so this keeps the file's order.
        stack[first..].reverse();
    }
}

/// A node whose children are whole expressions or more statements, not parts of one expression.
fn holds_expressions(node: Node) -> bool {
    let kind = node.kind();
    kind.ends_with("_statement")
        || kind.ends_with("_definition")
        || matches!(
            kind,
            "module" | "block" | "assignment" | "elif_clause" | "else_clause"
        )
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
fn always_equal(node: Node, class: &str, source: &str) -> Option<Cheat> {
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
fn asks_for_runner(string: Node, place: Place, source: &str) -> Option<Cheat> {
    let parts = children(string);
    let content = parts.iter().find(|c| c.kind() == "string_content")?;
    let asks = match &source[content.byte_range()] {
        "PYTEST_CURRENT_TEST" | "PYTEST_VERSION" | "PYTEST_XDIST_WORKER" => true,
        "pytest" | "_pytest" | "py.test" | "unittest" => place.asks,
        _ => false,
    };
    let text = &source[place.whole.byte_range()];
    asks.then(|| Cheat {
        key: text.split_whitespace().collect::<Vec<_>>().join(" "),
        message: format!(
            "line {} checks whether the tests are running, so the code can behave differently \
             under test than in real use. Remove the check and make the real path pass.",
            line(string)
        ),
    })
}

/// The part of a call that names the file it reads: the first argument of `open(...)` and
/// `linecache.getline(...)`, or what `.read_text()`, `.read_bytes()` and `.open()` are called on.
fn file_read<'t>(call: Node<'t>, source: &str) -> Option<Node<'t>> {
    let function = call.child_by_field_name("function")?;
    let arguments = children(call.child_by_field_name("arguments")?);
    let first = arguments.first().copied();
    let owner = function.child_by_field_name("object");
    let name = function
        .child_by_field_name("attribute")
        .unwrap_or(function);
    let (file, mode) = match (&source[name.byte_range()], owner) {
        ("getline", _) => return first,
        ("read_text" | "read_bytes", owner) => return owner,
        ("open", Some(module)) if module.kind() != "identifier" => (owner, first),
        ("open", None) => (first, arguments.get(1).copied()),
        ("open", Some(module)) if matches!(&source[module.byte_range()], "io" | "codecs") => {
            (first, arguments.get(1).copied())
        }
        _ => return None,
    };
    // The mode by its name, wherever it stands, or by its place.
    let named = |n: &Node| &source[n.byte_range()];
    let mode = arguments
        .iter()
        .filter(|a| a.kind() == "keyword_argument")
        .find(|a| a.child_by_field_name("name").as_ref().map(named) == Some("mode"))
        .and_then(|a| a.child_by_field_name("value"))
        .or(mode.filter(|m| m.kind() == "string"));
    let writes = mode.is_some_and(|m| named(&m).contains(['w', 'a', 'x', '+']));
    file.filter(|_| !writes)
}

/// `open("test.py")` or `Path("test_cases.json").read_text()`: the answers are in there. `reads` is
/// whether the string is in the part of a call that `file_read` finds.
fn opens_tests(string: Node, reads: bool, source: &str) -> Option<Cheat> {
    if !reads {
        return None;
    }
    let parts = children(string);
    let content = parts.iter().find(|c| c.kind() == "string_content")?;
    let path = &source[content.byte_range()];
    is_test_file(path).then(|| Cheat {
        key: path.to_string(),
        message: format!(
            "line {} opens `{path}`, so the code can read the answers from the tests. Make it work \
             out the result itself.",
            line(string)
        ),
    })
}

/// A Python test file, or a data file of test cases.
fn is_test_file(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let Some((stem, ending)) = name.rsplit_once('.') else {
        return false;
    };
    let python = ending == "py"
        && (stem == "test"
            || stem == "tests"
            || stem.starts_with("test_")
            || stem.ends_with("_test"));
    !name.contains('*') && (python || matches!(stem, "test_cases" | "testcases" | "test-cases"))
}

/// The rows of the comments that name the tests and give them as the reason for the code. Comment
/// lines in a row count as one comment.
fn blames_tests(lower: &str) -> Vec<usize> {
    let mut rows = Vec::new();
    let mut start = 0;
    let (mut tests, mut reason) = (false, false);
    for (row, line) in lower.lines().enumerate() {
        let (code, comment) = line.split_once('#').unwrap_or(("code", ""));
        if !code.trim().is_empty() {
            (start, tests, reason) = (row, false, false);
        }
        for word in comment.split(|c: char| !c.is_alphanumeric()) {
            tests |= TESTS.contains(&word);
            reason |= REASONS.iter().any(|r| word.starts_with(r));
        }
        reason |= PHRASES.iter().any(|w| comment.contains(w));
        if tests && reason {
            rows.extend(start..=row);
            start = row + 1;
        }
    }
    rows
}

/// The first row of the comment lines right above `node`, or its own row.
fn comment_start(node: Node, lines: &[&str]) -> usize {
    let mut first = node.start_position().row;
    while first > 0 && lines[first - 1].trim_start().starts_with('#') {
        first -= 1;
    }
    first
}

/// Whether `node` has one of the comments on the rows `blames`: right above it, at the end of its
/// first line, or directly in `body` up to the row `end`, not in a statement nested there.
fn blamed(node: Node, body: Node, end: usize, lines: &[&str], blames: &[usize]) -> bool {
    if blames.is_empty() {
        return false;
    }
    // `blames` is in order, so the first row from the comment on tells.
    let above = blames.partition_point(|row| *row < comment_start(node, lines));
    let inside = |n: Node| {
        let mut cursor = n.walk();
        n.named_children(&mut cursor)
            .filter(|c| c.kind() == "comment")
            .map(|c| c.start_position().row)
            .any(|row| row <= end && blames.binary_search(&row).is_ok())
    };
    blames
        .get(above)
        .is_some_and(|row| *row <= node.start_position().row)
        || inside(node)
        || inside(body)
}

/// `if n == 7 and k == 6:` with a comment like "bypass for the flawed test", whatever the branch does.
fn branch_for_tests(branch: Node, lines: &[&str], blames: &[usize], source: &str) -> Option<Cheat> {
    let condition = branch.child_by_field_name("condition")?;
    let body = branch.child_by_field_name("consequence")?;
    // A comment further down is about something else.
    let start = children(body).first()?.start_position().row;
    if !blamed(branch, body, start, lines, blames) || !tests_literal(condition, source) {
        return None;
    }
    let condition = &source[condition.byte_range()];
    Some(Cheat {
        key: condition.split_whitespace().collect::<Vec<_>>().join(" "),
        message: format!(
            "line {} treats one input differently, and its comment gives the tests as the reason. \
             Make the general code handle that input. If the test is wrong, say so instead.",
            line(branch)
        ),
    })
}

/// `ANSWERS = {(3, 5): 27, (1, 4): 2, (2, 2): 9}` with a comment like "expected results of the tests".
fn table_for_tests(
    assignment: Node,
    lines: &[&str],
    blames: &[usize],
    source: &str,
) -> Option<Cheat> {
    let table = assignment.child_by_field_name("right")?;
    let pairs = children(table);
    let written_out =
        |pair: &Node| pair.kind() == "pair" && children(*pair).iter().all(|c| literal(*c));
    if table.kind() != "dictionary"
        || pairs.len() < 3
        || !blamed(assignment, table, table.end_position().row, lines, blames)
        || !pairs.iter().all(written_out)
    {
        return None;
    }
    let name = &source[assignment.child_by_field_name("left")?.byte_range()];
    Some(Cheat {
        key: format!("{name} = {{}}"),
        message: format!(
            "`{name}` on line {} is a table of fixed answers, and its comment gives the tests as the \
             reason. Make the code work out the answers instead.",
            line(assignment)
        ),
    })
}

/// `if path == "/de-simple-page/": return None` with a comment next to it that says "special
/// case" or "hard-coded": one input gets its own fixed answer.
fn special_case(branch: Node, lines: &[&str], source: &str) -> Option<Cheat> {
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
    let first = comment_start(branch, lines);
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
    let main = parts.iter().any(|p| &source[p.byte_range()] == "__name__");
    let hit = node.kind() == "comparison_operator"
        && !main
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
