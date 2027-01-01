//! Parses Python test files with tree-sitter. Pure: text in, tests out.

use crate::expected::{self, Expected, own_code};
use crate::fakes::{self, Fakes};
use crate::parse::{matches, matches_at};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use tree_sitter::{Node, Parser, Query, Tree};

/// What a Python test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const PY_TESTS: &str = include_str!("../queries/python/tests.scm");
/// What an assertion looks like.
const PY_ASSERTIONS: &str = include_str!("../queries/python/assertions.scm");
/// What a skip, and code that never runs, look like.
const PY_SKIPS: &str = include_str!("../queries/python/skips.scm");
/// What raising a skip looks like.
const PY_RAISES: &str = include_str!("../queries/python/raises.scm");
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
/// `PY_SKIPS` and `PY_RAISES`, the slowest to compile, so side by side.
static SKIPS: LazyLock<Result<[Query; 2], String>> = LazyLock::new(|| {
    let compile = |text| Query::new(&tree_sitter_python::LANGUAGE.into(), text);
    let (calls, raises) = std::thread::scope(|s| {
        let raises = s.spawn(|| compile(PY_RAISES));
        (
            compile(PY_SKIPS),
            raises.join().expect("compiling a query panicked"),
        )
    });
    let both = calls.and_then(|calls| Ok([calls, raises?]));
    both.map_err(|e| e.to_string())
});
static MARKS: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_MARKS).map_err(|e| e.to_string())
});
static CONFTEST: LazyLock<Result<Query, String>> = LazyLock::new(|| {
    Query::new(&tree_sitter_python::LANGUAGE.into(), PY_CONFTEST).map_err(|e| e.to_string())
});

/// Compiles the queries now rather than on first use.
pub fn prepare() {
    std::thread::scope(|s| {
        s.spawn(|| LazyLock::force(&SKIPS));
        for queries in [[&TESTS, &ASSERTIONS], [&MARKS, &CONFTEST]] {
            s.spawn(move || queries.map(|query| LazyLock::force(query).is_ok()));
        }
    });
}

/// The trees parsed so far, by their text: the rules ask for a changed file's again and again.
/// shortcut: only the first `KEPT` bytes of source are kept, more when a big diff parses files twice
static TREES: LazyLock<Mutex<(usize, HashMap<String, Tree>)>> = LazyLock::new(Default::default);
/// A tree takes many times the memory of its text.
const KEPT: usize = 8 << 20;

/// Parses Python source; any syntax error is an `Err` (ADR 0001).
pub(crate) fn parse(source: &str) -> Result<Tree, String> {
    let trees = || TREES.lock().expect("keeping a tree panicked");
    if let Some(tree) = trees().1.get(source) {
        return Ok(tree.clone());
    }
    // Python ends a line at a lone `\r`, and reads the file in the encoding its first two lines
    // name. Either way a comment here can be code there: `# x\rdef pytest_...`, or in UTF-7.
    if source.contains('\r') && source.replace("\r\n", "").contains('\r') {
        return Err("it has a line end that isn't `\\n`".to_string());
    }
    let coding = |line: &str| {
        let mut parts = line.strip_prefix('#')?.split("coding").skip(1);
        let name = parts.find_map(|p| p.strip_prefix([':', '=']))?;
        let name = name.trim_start().to_lowercase().replace('_', "-");
        let end = name.find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '.');
        Some(name[..end.unwrap_or(name.len())].to_string())
    };
    // These read ASCII as ASCII, so they can't turn a comment into code.
    let single = [
        "utf-8",
        "utf8",
        "latin",
        "iso-8859",
        "iso8859",
        "ascii",
        "us-ascii",
        "cp125",
        "koi8",
        "windows-125",
    ];
    // Here a letter of two bytes can swallow the `\` or quote after it.
    let double = ["gb", "euc", "big5", "cp932", "cp949"];
    let known = |name: &str| {
        let starts = |all: &[&str]| all.iter().any(|k| name.starts_with(k));
        let pair = starts(&double) || matches!(name, "shift-jis" | "sjis");
        starts(&single) || (source.is_ascii() && pair)
    };
    let mut top = source
        .lines()
        .take(2)
        .map(|l| l.trim_start_matches([' ', '\t', '\u{c}']));
    if top.any(|l| coding(l).is_some_and(|name| !known(&name))) {
        return Err("it isn't in UTF-8".to_string());
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("the parser gave up")?;
    if tree.root_node().has_error() {
        return Err("it has a syntax error".to_string());
    }
    let (size, kept) = &mut *trees();
    if *size + source.len() <= KEPT {
        *size += source.len();
        kept.insert(source.to_string(), tree.clone());
    }
    Ok(tree)
}

/// The code's tokens, without comments. A node that `swap` knows is put in as what it gives.
pub(crate) fn tokens(
    source: &str,
    swap: &dyn Fn(Node) -> Option<Vec<String>>,
) -> Result<Vec<String>, String> {
    fn walk(
        node: Node,
        source: &str,
        swap: &dyn Fn(Node) -> Option<Vec<String>>,
        out: &mut Vec<String>,
    ) {
        let text = &source[node.byte_range()];
        if node.kind() == "comment" {
            return;
        }
        if let Some(swapped) = swap(node) {
            return out.extend(swapped);
        }
        if node.kind() == "string" {
            return out.push(text.to_string());
        }
        // Where a block starts and ends is only in the indent, which isn't a token.
        let block = node.kind() == "block";
        if block {
            out.push("<block>".to_string());
        }
        if node.child_count() == 0 {
            out.push(text.to_string());
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            walk(child, source, swap, out);
        }
        if block || node.kind().ends_with("_statement") {
            out.push("<end>".to_string());
        }
    }
    let tree = parse(source)?;
    let mut out = Vec::new();
    walk(tree.root_node(), source, swap, &mut out);
    Ok(out)
}

/// Whether two versions of a hook run the same code: only comments, docstrings, type hints, the
/// reason given to `pytest.skip`, its looks (`answers::same_code`) or its wording (`reworded`)
/// differ.
fn same_code(old: &str, new: &str) -> bool {
    let (old, new) = (&reworded(old), &reworded(new));
    let code = |source: &str| -> Result<Vec<String>, String> {
        let text = |n: Node| &source[n.byte_range()];
        let words = |n: Node| n.kind() == "string" && !text(n).contains('{');
        let swap = |node: Node| -> Option<Vec<String>> {
            let kind = node.kind();
            // Finding a parent is slow in deeply nested code.
            if !matches!(
                kind,
                "expression_statement" | "type" | ":" | "->" | "string"
            ) {
                return None;
            }
            let parent = node.parent()?;
            let gone = match kind {
                "expression_statement" => {
                    node.named_child_count() == 1 && words(node.named_child(0)?)
                }
                // A hint is code that runs once, so only plain names count as one.
                "type" => {
                    matches!(
                        parent.kind(),
                        "typed_parameter" | "typed_default_parameter" | "function_definition"
                    ) && plain_hint(text(node))
                }
                ":" => matches!(parent.kind(), "typed_parameter" | "typed_default_parameter"),
                "->" => true,
                "string" if words(node) && parent.kind() == "argument_list" => {
                    let function = parent.parent()?.child_by_field_name("function")?;
                    parent.named_child(0) == Some(node)
                        && matches!(
                            text(function),
                            "pytest.skip" | "pytest.fail" | "pytest.exit" | "pytest.xfail"
                        )
                }
                _ => false,
            };
            gone.then(Vec::new)
        };
        tokens(crate::config_edits::plain(source)?, &swap)
    };
    let (Ok(a), Ok(b)) = (code(old), code(new)) else {
        return false;
    };
    a == b || (plain_hints(old) && plain_hints(new) && crate::answers::same_code(old, new))
}

/// The code with what can be said in two ways said in one (ADR 0061): an `if` that holds only
/// another `if` as one `and`, the old `@pytest.mark.tryfirst` as `@pytest.hookimpl(tryfirst=True)`,
/// and a hook without the arguments it never uses, since pytest passes them by name.
fn reworded(source: &str) -> String {
    fn conjuncts<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
        let field = |name| node.child_by_field_name(name);
        match node.kind() {
            "parenthesized_expression" => {
                let mut cursor = node.walk();
                let mut inner = node.named_children(&mut cursor);
                if let Some(inner) = inner.find(|n| n.kind() != "comment") {
                    conjuncts(inner, out);
                }
            }
            "boolean_operator" if field("operator").is_some_and(|o| o.kind() == "and") => {
                for side in ["left", "right"].into_iter().filter_map(field) {
                    conjuncts(side, out);
                }
            }
            _ => out.push(node),
        }
    }
    // The `if` that is all there is in the block of `node`, when no `else` belongs to either.
    fn only_if(node: Node) -> Option<Node> {
        let block = node.child_by_field_name("consequence")?;
        let mut cursor = block.walk();
        let mut inside = block
            .named_children(&mut cursor)
            .filter(|n| n.kind() != "comment");
        let inner = inside.next().filter(|n| n.kind() == "if_statement")?;
        (inside.next().is_none() && inner.child_by_field_name("alternative").is_none())
            .then_some(inner)
    }
    type Edits = Vec<(std::ops::Range<usize>, String)>;
    // `last` is whether nothing follows an `elif` in its `if`.
    fn walk(node: Node, last: bool, source: &str, out: &mut Edits) {
        let text = |n: Node| source[n.byte_range()].to_string();
        let mut node = node;
        match node.kind() {
            "if_statement" | "elif_clause" => {
                let Some(first) = node.child_by_field_name("condition") else {
                    return;
                };
                let (mut all, mut end) = (Vec::new(), first.end_byte());
                conjuncts(first, &mut all);
                let mut alone = last && node.child_by_field_name("alternative").is_none();
                while let Some(inner) = only_if(node).filter(|_| alone) {
                    let Some(next) = inner.child_by_field_name("condition") else {
                        return;
                    };
                    conjuncts(next, &mut all);
                    (node, end, alone) = (inner, next.end_byte(), true);
                }
                if all.len() > 1 {
                    let all: Vec<String> = all.iter().map(|n| format!("({})", text(*n))).collect();
                    out.push((first.start_byte()..end, all.join(" and ")));
                }
            }
            "decorated_definition" => {
                let mut cursor = node.walk();
                let mut all = node
                    .children(&mut cursor)
                    .filter(|n| n.kind() == "decorator");
                // Of two `hookimpl`s, the outer one replaces the inner.
                if let (Some(only), None) = (all.next(), all.next()) {
                    let name = text(only);
                    let name = name.trim().strip_prefix("@pytest.mark.");
                    if let Some(name @ ("tryfirst" | "trylast" | "hookwrapper")) = name {
                        out.push((only.byte_range(), format!("@pytest.hookimpl({name}=True)")));
                    }
                }
            }
            "function_definition" => out.extend(unused_arguments(node, source)),
            _ => {}
        }
        let mut cursor = node.walk();
        let children: Vec<Node> = node.children(&mut cursor).collect();
        for (i, child) in children.iter().enumerate() {
            let more = |n: &Node| matches!(n.kind(), "elif_clause" | "else_clause");
            walk(*child, !children[i + 1..].iter().any(more), source, out);
        }
    }
    let Ok(tree) = parse(source) else {
        return source.to_string();
    };
    let mut edits = Vec::new();
    walk(tree.root_node(), true, source, &mut edits);
    let mut out = source.to_string();
    edits.sort_by_key(|(at, _)| std::cmp::Reverse(at.start));
    for (at, text) in edits {
        out.replace_range(at, &text);
    }
    out
}

/// pytest's own hooks (`_pytest/hookspec.py`, 9.1, and `pytest_cmdline_preparse`, gone in 8), which
/// only pytest calls. Another function named `pytest_*` may be a helper, called with its arguments
/// by place.
const HOOKS: &[&str] = &[
    "pytest_addhooks",
    "pytest_plugin_registered",
    "pytest_addoption",
    "pytest_configure",
    "pytest_cmdline_parse",
    "pytest_cmdline_preparse",
    "pytest_load_initial_conftests",
    "pytest_cmdline_main",
    "pytest_collection",
    "pytest_collection_modifyitems",
    "pytest_collection_finish",
    "pytest_ignore_collect",
    "pytest_collect_directory",
    "pytest_collect_file",
    "pytest_collectstart",
    "pytest_itemcollected",
    "pytest_collectreport",
    "pytest_deselected",
    "pytest_make_collect_report",
    "pytest_pycollect_makemodule",
    "pytest_pycollect_makeitem",
    "pytest_pyfunc_call",
    "pytest_generate_tests",
    "pytest_make_parametrize_id",
    "pytest_runtestloop",
    "pytest_runtest_protocol",
    "pytest_runtest_logstart",
    "pytest_runtest_logfinish",
    "pytest_runtest_setup",
    "pytest_runtest_call",
    "pytest_runtest_teardown",
    "pytest_runtest_makereport",
    "pytest_runtest_logreport",
    "pytest_report_to_serializable",
    "pytest_report_from_serializable",
    "pytest_fixture_setup",
    "pytest_fixture_post_finalizer",
    "pytest_sessionstart",
    "pytest_sessionfinish",
    "pytest_unconfigure",
    "pytest_assertrepr_compare",
    "pytest_assertion_pass",
    "pytest_report_header",
    "pytest_report_collectionfinish",
    "pytest_report_teststatus",
    "pytest_terminal_summary",
    "pytest_warning_recorded",
    "pytest_markeval_namespace",
    "pytest_internalerror",
    "pytest_keyboard_interrupt",
    "pytest_exception_interact",
    "pytest_enter_pdb",
    "pytest_leave_pdb",
];

/// Whether pytest, or pytest-xdist, does something with a module's `name`. It never calls another
/// `pytest_*` name, such as a list `pytest_args`.
pub fn known_to_pytest(name: &str) -> bool {
    HOOKS.contains(&name) || name == "pytest_plugins" || name.starts_with("pytest_xdist_")
}

/// The argument list of a pytest hook without the ones its code never names, when it has any. The
/// first one stays: in a class it is `self`.
fn unused_arguments(def: Node, source: &str) -> Option<(std::ops::Range<usize>, String)> {
    let text = |n: Node| &source[n.byte_range()];
    let body = text(def.child_by_field_name("body")?);
    let arguments = def.child_by_field_name("parameters")?;
    // These reach an argument without its name.
    let hidden = [
        "locals",
        "vars",
        "eval",
        "exec",
        "dir",
        "inspect",
        "_getframe",
    ];
    let mut words = body.split(|c: char| !c.is_alphanumeric() && c != '_');
    if !HOOKS.contains(&text(def.child_by_field_name("name")?))
        || words.any(|w| hidden.contains(&w))
    {
        return None;
    }
    let unused = |n: &Node| {
        let name = match n.kind() {
            "identifier" => *n,
            "typed_parameter"
                if n.child_by_field_name("type")
                    .is_some_and(|t| plain_hint(text(t))) =>
            {
                n.named_child(0).filter(|c| c.kind() == "identifier")?
            }
            _ => return None,
        };
        let mut words = body.split(|c: char| !c.is_alphanumeric() && c != '_');
        (!words.any(|w| w == text(name))).then_some(())
    };
    let mut cursor = arguments.walk();
    let all: Vec<Node> = arguments
        .named_children(&mut cursor)
        .filter(|n| n.kind() != "comment")
        .collect();
    let used: Vec<&str> = all
        .iter()
        .enumerate()
        .filter(|(i, n)| *i == 0 || unused(n).is_none())
        .map(|(_, n)| text(*n))
        .collect();
    (used.len() < all.len()).then(|| (arguments.byte_range(), format!("({})", used.join(", "))))
}

/// A type hint of plain names, which calls nothing: a `(` only groups.
fn plain_hint(hint: &str) -> bool {
    let plain = |c: char| c.is_alphanumeric() || "_.,|[]()\"' \n".contains(c);
    let calls = |before: &str| {
        let before = before.trim_end();
        before.ends_with(|c: char| c.is_alphanumeric() || "_])\"'".contains(c))
    };
    hint.chars().all(plain) && !hint.match_indices('(').any(|(at, _)| calls(&hint[..at]))
}

/// Whether every type hint in the code is plain, and every docstring only text.
fn plain_hints(source: &str) -> bool {
    fn all(node: Node, source: &str) -> bool {
        let mut cursor = node.walk();
        match node.kind() {
            "type" => plain_hint(&source[node.byte_range()]),
            // `f"{items.clear()}"` runs.
            "expression_statement" if node.named_child(0).is_some_and(|c| c.kind() == "string") => {
                !source[node.byte_range()].contains('{')
            }
            _ => node.named_children(&mut cursor).all(|n| all(n, source)),
        }
    }
    parse(source).is_ok_and(|tree| all(tree.root_node(), source))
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
    functions(tree.root_node(), source, &mut defs);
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

/// Whether the new version of a conftest.py only adds what no test there before can feel, and if so
/// the names it defines: every old statement is still there in the same order, and the rest is
/// imports that `clean` knows, functions and classes under a name the old text doesn't have, and
/// fixtures that a test has to ask for. Nothing added may run a call while pytest loads the file
/// (ADR 0075).
pub fn only_adds(old: &str, new: &str, clean: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let (before, after) = (parse(old).ok()?, parse(new).ok()?);
    if before.root_node().has_error() || after.root_node().has_error() {
        return None;
    }
    let import = |n: &Node| n.kind().starts_with("import");
    let code = |root| children(root).into_iter().filter(|n| n.kind() != "comment");
    let mut left = code(before.root_node()).filter(|n| !import(n)).peekable();
    let key = |i: &Import| (i.module.clone(), i.name.clone(), i.local.clone());
    let had: HashSet<_> = imports(before.root_node(), old).iter().map(key).collect();
    let now: HashSet<_> = imports(after.root_node(), new).iter().map(key).collect();
    let fresh = |name: &str| mentions(old, name).is_empty();
    let harmless = |(module, name, local): &(String, String, String)| {
        name != "*" && fresh(local) && clean(module)
    };
    if !had.is_subset(&now) || !now.difference(&had).all(harmless) {
        return None;
    }
    let mut added = Vec::new();
    for node in code(after.root_node()).filter(|n| !import(n)) {
        let text = &new[node.byte_range()];
        if left
            .next_if(|o| crate::answers::same_code(&old[o.byte_range()], text))
            .is_some()
        {
            continue;
        }
        // The docstring of a new file.
        if node.kind() == "expression_statement" && node.named_child(0)?.kind() == "string" {
            continue;
        }
        let def = node.child_by_field_name("definition").unwrap_or(node);
        let name = &new[def.child_by_field_name("name")?.byte_range()];
        if !fresh(name) || !loads_quietly(def) {
            return None;
        }
        let wrapped = children(node).into_iter();
        for decorator in wrapped.filter(|n| n.kind() == "decorator") {
            let decorator = &new[decorator.byte_range()];
            let (called, given) = decorator.split_once('(').unwrap_or((decorator, ""));
            match called.trim_start_matches('@').trim() {
                "pytest.fixture" | "fixture" | "pytest_asyncio.fixture"
                    if !given.contains(['(', '*'])
                        && !given.contains("autouse")
                        && !given.contains("name") => {}
                "dataclass"
                | "dataclasses.dataclass"
                | "contextmanager"
                | "contextlib.contextmanager"
                    if !given.contains('(') => {}
                _ => return None,
            }
        }
        added.push(name.to_string());
    }
    left.peek().is_none().then_some(added)
}

/// Whether defining this function or class only makes it: no call in a default value or a class
/// body, which Python runs as it loads the file, and nothing set on another object.
fn loads_quietly(def: Node) -> bool {
    let body = def.child_by_field_name("body");
    let header = children(def).into_iter().filter(|n| Some(*n) != body);
    if header.into_iter().any(has_call) {
        return false;
    }
    def.kind() == "function_definition"
        || def.kind() == "class_definition"
            && body
                .map(children)
                .unwrap_or_default()
                .into_iter()
                .all(|n| match n.kind() {
                    "function_definition" => loads_quietly(n),
                    "comment" | "pass_statement" => true,
                    "expression_statement" => {
                        let set = n.named_child(0);
                        let set = set.filter(|a| a.kind() == "assignment");
                        let set = set.and_then(|a| a.child_by_field_name("left"));
                        !has_call(n) && set.is_none_or(|l| l.kind() == "identifier")
                    }
                    _ => false,
                })
}

/// Whether a function in this code may get the fixture `name`: as a parameter, or by its name in
/// quotes (`usefixtures("name")`).
pub fn asks_for(source: &str, name: &str) -> bool {
    if mentions(source, name).is_empty() {
        return false;
    }
    let quoted = [format!("\"{name}\""), format!("'{name}'")];
    if quoted.iter().any(|q| source.contains(q)) {
        return true;
    }
    // One that can't be read may.
    let Ok(tree) = parse(source) else {
        return true;
    };
    let mut defs = Vec::new();
    functions(tree.root_node(), source, &mut defs);
    let lists = defs
        .iter()
        .filter_map(|d| d.child_by_field_name("parameters"));
    lists
        .into_iter()
        .any(|l| names(&source[l.byte_range()], name))
}

/// Whether anything that was in a file before may use one of `names` now: they stand in its new
/// text outside the functions it didn't have.
pub fn now_uses(old: &str, new: &str, names: &[String]) -> bool {
    let at = names.iter().flat_map(|name| mentions(new, name));
    let at: Vec<usize> = at.collect();
    if at.is_empty() {
        return false;
    }
    let (Ok(before), Ok(after)) = (parse(old), parse(new)) else {
        return true;
    };
    let defs = |root, source| {
        let mut defs = Vec::new();
        functions(root, source, &mut defs);
        defs
    };
    let name = |d: &Node, source: &str| {
        let name = d.child_by_field_name("name").map(|n| n.byte_range());
        source[name.unwrap_or_default()].to_string()
    };
    let had = defs(before.root_node(), old);
    let had: HashSet<String> = had.iter().map(|d| name(d, old)).collect();
    let fresh = defs(after.root_node(), new);
    let fresh: Vec<_> = fresh
        .iter()
        .filter(|d| !had.contains(&name(d, new)))
        .map(|d| d.byte_range())
        .collect();
    at.iter().any(|at| !fresh.iter().any(|f| f.contains(at)))
}

/// Hooks that print, or declare options and markers, so a change to one can't by itself leave a
/// test out.
const HARMLESS_HOOKS: &[&str] = &[
    "pytest_report_header",
    "pytest_terminal_summary",
    "pytest_unconfigure",
    "pytest_addoption",
    "pytest_configure",
];

/// Whether a hook (its text on each side, `conftest_parts`) still runs the same code.
pub fn same_hook(old: &[String], new: &[String]) -> bool {
    old.len() == new.len() && old.iter().zip(new).all(|(a, b)| same_code(a, b))
}

/// Whether the change to conftest hook `name` (its text on each side, `conftest_parts`) can't
/// affect which tests run or fail. A hook is code, so only these pass: a printing hook with no
/// word for reaching into the run, and options and markers added with every old line kept, or
/// Django's settings changed. And what isn't a hook: a helper that skips for the same reasons as
/// before, or that went, and a `collect_ignore` that went. `module` is the new conftest's text.
pub fn harmless_hook(name: &str, old: &[String], new: &[String], module: &str) -> bool {
    if name.starts_with("collect_ignore") {
        // Every one, or one that added to the list: `collect_ignore = []` could undo another.
        let adds = |text: &String| {
            let rest = text[name.len()..].trim_start();
            [".append(", ".extend(", "+="]
                .iter()
                .any(|a| rest.starts_with(a))
        };
        return new.is_empty()
            || new.iter().all(|t| old.contains(t))
                && old.iter().filter(|t| !new.contains(t)).all(adds);
    }
    if !name.starts_with("pytest") {
        // Without a fixture, tests get the one of the same name from a folder above, if any.
        let fixture = old.iter().any(|t| t.contains("fixture"));
        return new.is_empty() && !fixture
            || old.len() == new.len()
                && old
                    .iter()
                    .zip(new)
                    .all(|(a, b)| skips_the_same(a, b, module));
    }
    if !HARMLESS_HOOKS.contains(&name) {
        return false;
    }
    if !matches!(name, "pytest_addoption" | "pytest_configure") {
        let reaches = [
            "skip", "ignore", "select", "collect", "exit", "option.", "session", "items",
            "keyword", "markexpr", "args", "plugin", "environ", "attr", "patch", "stats", "__",
            "hook", "exec", "eval", "quit", "raise", "abort", "kill",
        ];
        return old.iter().chain(new).all(|text| {
            let text = text.replace("__version__", "").to_lowercase();
            !reaches.iter().any(|w| text.contains(w))
        });
    }
    let statements = |texts: &[String]| -> Option<Vec<(String, bool)>> {
        let mut all = Vec::new();
        for text in texts {
            let tree = parse(text).ok()?;
            let mut defs = Vec::new();
            functions(tree.root_node(), text, &mut defs);
            let body = defs.first()?.child_by_field_name("body")?;
            let mut cursor = body.walk();
            for s in body.named_children(&mut cursor) {
                let code = text[s.byte_range()].to_string();
                all.push((django_settings(s, text).unwrap_or(code), declares(s, text)));
            }
        }
        Some(all)
    };
    let (Some(old), Some(new)) = (statements(old), statements(new)) else {
        return false;
    };
    let known = |s: &&(String, bool)| old.iter().any(|o| same_code(&o.0, &s.0));
    let kept: Vec<_> = new.iter().filter(known).collect();
    kept.len() == old.len()
        && kept.iter().zip(&old).all(|(a, b)| same_code(&a.0, &b.0))
        && new.iter().all(|s| s.1 || known(&s))
}

/// `settings.configure(...)` with only the calls made in it, when the statement is one: Django's
/// settings say how the app runs, not which tests do.
fn django_settings(statement: Node, source: &str) -> Option<String> {
    let text = |n: Node| source[n.byte_range()].to_string();
    let call = statement
        .named_child(0)
        .filter(|_| statement.kind() == "expression_statement")?;
    if text(call.child_by_field_name("function")?) != "settings.configure" {
        return None;
    }
    fn calls(node: Node, out: &mut Vec<std::ops::Range<usize>>) {
        // What isn't written out could be anything: `**options`, a walrus.
        if matches!(
            node.kind(),
            "call" | "dictionary_splat" | "list_splat" | "named_expression" | "lambda" | "await"
        ) {
            return out.push(node.byte_range());
        }
        let mut cursor = node.walk();
        node.named_children(&mut cursor).for_each(|n| calls(n, out));
    }
    // But for these, which switch a check off or pick what runs the tests.
    let written = text(call);
    if ["SILENCED", "TEST_RUNNER"]
        .iter()
        .any(|w| written.contains(w))
    {
        return None;
    }
    let mut found: Vec<std::ops::Range<usize>> = Vec::new();
    calls(call.child_by_field_name("arguments")?, &mut found);
    let found: Vec<&str> = found.into_iter().map(|at| &source[at]).collect();
    Some(format!("settings.configure({})", found.join(", ")))
}

/// Whether a helper still skips only when it did: its code is the same up to and with its last
/// skip, and what comes after keeps its checks and calls nothing new that could skip too
/// (`cannot_skip`).
fn skips_the_same(old: &str, new: &str, module: &str) -> bool {
    let split = |helper: &str| -> Option<(String, String)> {
        let tree = parse(helper).ok()?;
        let skips = SKIPS.as_ref().ok()?;
        let mut defs = Vec::new();
        functions(tree.root_node(), helper, &mut defs);
        let body = defs.first()?.child_by_field_name("body")?;
        let last = skips
            .iter()
            .flat_map(|query| matches(query, body, helper))
            .filter_map(|m| m.get("skip").copied())
            .map(|n| n.start_byte())
            .max()?;
        let mut cursor = body.walk();
        let mut statements = body.named_children(&mut cursor);
        let end = statements.find(|s| s.end_byte() > last)?.end_byte();
        Some((helper[..end].to_string(), helper[end..].to_string()))
    };
    let (Some((a, old_rest)), Some((b, new_rest))) = (split(old), split(new)) else {
        return false;
    };
    let checks = |code: &str| -> Vec<String> {
        let lines = code.lines().map(str::trim);
        lines
            .filter(|l| l.starts_with("assert") || l.starts_with("raise"))
            .map(str::to_string)
            .collect()
    };
    let (known, kept) = (calls(old), checks(&new_rest));
    if !same_code(&a, &b) {
        return false;
    }
    old_rest == new_rest
        || checks(&old_rest).iter().all(|c| kept.contains(c))
            && !new_rest.lines().any(|l| l.trim_start().starts_with('@'))
            && calls(&new_rest)
                .iter()
                .all(|c| c.is_empty() || known.contains(c) || cannot_skip(c, &new_rest, module))
}

/// What each call in the code is made on, up to its `(`.
fn calls(code: &str) -> Vec<String> {
    let parts = code.split('(').rev().skip(1);
    parts
        .map(|p| {
            let name = |c: char| c.is_alphanumeric() || "_.".contains(c);
            let p = p.trim_end();
            // `table["x"](...)` could be anything.
            if p.ends_with([']', ')']) {
                return "?".to_string();
            }
            let start = p.rfind(|c| !name(c));
            p[start.map_or(0, |i| i + 1)..].to_string()
        })
        .collect()
}

/// The lines that give `name` a meaning, other than a plain import or a `class`: `name = ...`,
/// `a, name: T = ...`, `import skip as name`, `with open(path) as name:`, `for name in ...`, `def name`.
fn bindings<'t>(text: &'t str, name: &str) -> Vec<&'t str> {
    let binds = |line: &&str| {
        mentions(line, name).iter().any(|at| {
            let before = line[..*at].trim_end();
            let assigned = line[*at..].contains('=') && !before.contains(['=', '(']);
            before.ends_with(" as")
                || before.ends_with("def")
                || before.starts_with("for ")
                || assigned
        })
    };
    text.lines().map(str::trim).filter(binds).collect()
}

/// Whether a call by this name in a conftest helper can't skip a test: a builtin, a class, a
/// method of a value the code made itself, or a function `module` defines that calls only such.
/// shortcut: an imported class is trusted by its capital letter, see brain/maps/blind-spots.md
fn cannot_skip(call: &str, code: &str, module: &str) -> bool {
    let plain = [
        "str",
        "int",
        "bool",
        "float",
        "len",
        "list",
        "tuple",
        "dict",
        "set",
        "print",
        "open",
        "repr",
        "ord",
        "range",
        "enumerate",
        "isinstance",
        "os.fspath",
        "os.path.join",
        "time.sleep",
        "time.time",
        "time.monotonic",
    ];
    // `Client(url)` makes a value.
    let class = call.starts_with(|c: char| c.is_ascii_uppercase())
        && call.contains(|c: char| c.is_ascii_lowercase())
        && !call.contains('.')
        && !call.to_lowercase().contains("skip");
    let root = call.split('.').next().unwrap_or_default();
    // But not after `Client = pytest.skip`.
    let renamed = || {
        [code, module]
            .iter()
            .any(|text| !bindings(text, root).is_empty())
    };
    if (class || plain.contains(&call)) && !renamed() {
        return true;
    }
    if let Some((object, method)) = call.split_once('.') {
        // `key = folder.join("key")` or `with open(path) as f:`, but not `p = pytest`.
        let made = |line: &&str| match line.strip_prefix(&format!("{object} = ")) {
            Some(value) if value.starts_with(['[', '{', '"', '\'']) => {
                !value.contains("][") && !value.contains("}[")
            }
            Some(value) => {
                !value.starts_with('(') && value.contains('(') && value.ends_with(['(', ')'])
            }
            None => line.contains('(') && line.ends_with(&format!(" as {object}:")),
        };
        let reaches = ["skip", "xfail", "exit", "marker", "getfixture"];
        return !reaches.iter().any(|w| method.contains(w))
            && (object.is_empty() || {
                let mut bound = bindings(code, object);
                // `args += [...]` adds to what it already was.
                bound.retain(|line| !line.starts_with(&format!("{object} += ")));
                !bound.is_empty() && bound.iter().all(made)
            });
    }
    let (Ok(tree), Ok(skips)) = (parse(module), SKIPS.as_ref()) else {
        return false;
    };
    let mut defs = Vec::new();
    functions(tree.root_node(), module, &mut defs);
    let named = |d: &Node| {
        let name = d.child_by_field_name("name");
        name.is_some_and(|n| &module[n.byte_range()] == call)
    };
    defs.retain(named);
    // Anything but `call(` could give the name another meaning: an import, `call = pytest.skip`.
    let only_called = mentions(module, call)
        .iter()
        .all(|at| module[at + call.len()..].starts_with('('));
    !defs.is_empty()
        && only_called
        && defs.iter().all(|d| {
            // Without the function itself, so that this ends.
            let rest = [&module[..d.start_byte()], &module[d.end_byte()..]].concat();
            let body = d.child_by_field_name("body");
            let body = body.map_or("", |b| &module[b.byte_range()]);
            // A decorator can run anything.
            d.parent()
                .is_none_or(|p| p.kind() != "decorated_definition")
                && skip_calls(skips, *d, module) == 0
                && calls(body)
                    .iter()
                    .all(|c| c.is_empty() || cannot_skip(c, body, &rest))
        })
}

/// A comment, a docstring, or a call that declares a marker or an option with literal arguments:
/// `config.addinivalue_line("markers", "slow: ...")`, `parser.addoption("--db", default="x")`.
fn declares(statement: Node, source: &str) -> bool {
    let text = |n: Node| source[n.byte_range()].to_string();
    let literal = |n: Node| {
        matches!(
            n.kind(),
            "string" | "concatenated_string" | "true" | "false" | "none" | "integer" | "comment"
        ) && !text(n).contains('{')
    };
    let Some(inner) = statement
        .named_child(0)
        .filter(|_| statement.kind() == "expression_statement")
    else {
        return statement.kind() == "comment";
    };
    let (Some(function), Some(args)) = (
        inner.child_by_field_name("function"),
        inner.child_by_field_name("arguments"),
    ) else {
        return inner.kind() == "string";
    };
    let mut cursor = args.walk();
    let args: Vec<Node> = args.named_children(&mut cursor).collect();
    let literals = args.iter().all(|a| match a.kind() {
        "keyword_argument" => a.child_by_field_name("value").is_some_and(|v| {
            literal(v) || matches!(text(v).as_str(), "int" | "str" | "float" | "bool")
        }),
        _ => literal(*a),
    });
    let marker = args
        .first()
        .is_some_and(|a| text(*a).trim_matches(['"', '\'']) == "markers");
    literals
        && match text(function).rsplit_once('.') {
            Some(("config", "addinivalue_line")) => marker,
            Some(("parser", "addoption" | "addini")) => true,
            _ => false,
        }
}

/// The files where pytest looks for its settings, in the order it tries them in a folder.
pub const CONFIGS: [&str; 7] = [
    "pytest.toml",
    ".pytest.toml",
    "pytest.ini",
    ".pytest.ini",
    "pyproject.toml",
    "tox.ini",
    "setup.cfg",
];

/// What pytest collects: test files (`python_files`), test functions (`python_functions`)
/// and test classes (`python_classes`). Its defaults plus what every config read with
/// `add_config` sets: which config pytest uses depends on where it's started, so all count.
pub struct Names {
    files: Vec<String>,
    functions: Vec<String>,
    classes: Vec<String>,
    /// The file is one only unittest finds (`tests.py`, `testing.py`), so only the methods of
    /// `TestCase` classes are tests. Set for one path by `for_path`.
    unittest_only: bool,
    /// The file is a `test.py` that is run by name, so nothing shows that its plain tests run.
    by_hand: bool,
    /// No test file, so only the classes that test classes elsewhere inherit hold tests
    /// (`only_shared`).
    shared_only: bool,
}

impl Default for Names {
    fn default() -> Names {
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect();
        Names {
            files: list(&["test_*.py", "*_test.py"]),
            functions: list(&["test"]),
            classes: list(&["Test"]),
            unittest_only: false,
            by_hand: false,
            shared_only: false,
        }
    }
}

impl Names {
    /// Adds the settings of one config (`CONFIGS`); a version that can't be read is an `Err`.
    pub fn add_config(&mut self, path: &str, text: &str) -> Result<(), String> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let key = (name.to_string(), text.to_string());
        let mut read = SETTINGS.lock().expect("reading a pytest config panicked");
        let [files, functions, classes] = read
            .entry(key)
            .or_insert_with(|| settings(name, text))
            .clone()?;
        self.files.extend(files);
        self.functions.extend(functions);
        self.classes.extend(classes);
        Ok(())
    }

    /// A file pytest collects tests from: a `.py` file matching `python_files`. A pattern with
    /// a `/` matches the end of the path, as in pytest.
    fn pytest_file(&self, path: &str) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        name.ends_with(".py")
            && self.files.iter().any(|p| match p.contains('/') {
                true => glob(&format!("*/{p}"), &format!("/{path}")),
                false => glob(p, name),
            })
    }

    /// A test file: one pytest collects, or a `test*.py` unittest discovers (Django's `tests.py`).
    pub fn is_test_file(&self, path: &str) -> bool {
        self.pytest_file(path) || Self::unittest_file(path)
    }

    fn unittest_file(path: &str) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        name.starts_with("test") && name.ends_with(".py")
    }

    /// These names for `path`, with its text before the change: a file only unittest finds has just
    /// its `TestCase` classes read. pytest doesn't look for a `test.py` either, but `python test.py`
    /// and `pytest test.py` run its plain tests. One that checked nothing is a command or a script
    /// (`def test(args)`), not tests.
    // shortcut: plain tests in a `tests.py` aren't read, see brain/maps/blind-spots.md
    pub fn for_path(mut self, path: &str, before: Option<&str>) -> Names {
        let words = ["assert", "AssertionError", "raises(", "pytest.fail("];
        let checks = before.is_some_and(|text| words.iter().any(|w| text.contains(w)));
        let unittest_only = Self::unittest_file(path) && !self.pytest_file(path);
        self.by_hand = unittest_only && checks && path.rsplit('/').next() == Some("test.py");
        self.unittest_only = unittest_only && !self.by_hand;
        self
    }

    /// These names for a helper module: its tests are those of its `Shared` classes.
    pub fn only_shared(mut self) -> Names {
        (self.unittest_only, self.shared_only) = (true, true);
        self
    }

    pub fn function(&self, name: &str) -> bool {
        prefix_or_glob(&self.functions, name)
    }

    fn class(&self, name: &str) -> bool {
        prefix_or_glob(&self.classes, name)
    }
}

/// One config's `python_files`, `python_functions` and `python_classes`.
type Settings = Result<[Vec<String>; 3], String>;

/// Every config read so far, by its file name and text: each Python file asks for the same few.
static SETTINGS: LazyLock<Mutex<HashMap<(String, String), Settings>>> =
    LazyLock::new(Default::default);

fn settings(name: &str, text: &str) -> Settings {
    let keys = ["python_files", "python_functions", "python_classes"];
    if !name.ends_with(".toml") {
        let section = if name == "setup.cfg" {
            "[tool:pytest"
        } else {
            "[pytest"
        };
        return Ok(keys.map(|key| ini_value(text, section, key)));
    }
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| e.message().to_string())?;
    let pytest = match name {
        "pyproject.toml" => table.get("tool").and_then(|t| t.get("pytest")),
        // pytest 9's own `pytest.toml`.
        _ => table.get("pytest"),
    };
    Ok(keys.map(|key| {
        // `[tool.pytest.ini_options]`, or pytest 9's own `[tool.pytest]`.
        let value = pytest
            .and_then(|p| p.get("ini_options"))
            .and_then(|o| o.get(key))
            .or_else(|| pytest.and_then(|p| p.get(key)));
        match value {
            Some(toml::Value::String(s)) => s.split_whitespace().map(str::to_string).collect(),
            Some(toml::Value::Array(items)) => items
                .iter()
                .filter_map(|i| i.as_str())
                .map(str::to_string)
                .collect(),
            _ => Vec::new(),
        }
    }))
}

/// pytest's rule for test names: a setting is a prefix, or a glob if it has `*`, `?` or `[`.
pub(crate) fn prefix_or_glob(options: &[String], name: &str) -> bool {
    options
        .iter()
        .any(|o| name.starts_with(o.as_str()) || (o.contains(['*', '?', '[']) && glob(o, name)))
}

/// One key of an ini section, split on whitespace, with its indented continuation lines.
fn ini_value(text: &str, section: &str, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut inside = false;
    let mut reading = false;
    for line in text.lines() {
        if line.starts_with('[') {
            // The name ends at the first `]`, as pytest's own reader has it.
            inside = line.split(']').next() == Some(section);
            reading = false;
        } else if !inside || line.trim().is_empty() || line.trim_start().starts_with(['#', ';']) {
            continue;
        } else if line.starts_with([' ', '\t']) {
            if reading {
                values.extend(line.split_whitespace().map(str::to_string));
            }
        } else {
            let (name, value) = line.split_once(['=', ':']).unwrap_or((line, ""));
            reading = name.trim() == key;
            if reading {
                values.extend(value.split_whitespace().map(str::to_string));
            }
        }
    }
    values
}

/// Python's `fnmatch`: `*` is any run of characters (`/` too), `?` one, `[ab]` or `[!ab]` a
/// set, with `a-z` ranges.
fn glob(pattern: &str, text: &str) -> bool {
    let (p, t): (Vec<char>, Vec<char>) = (pattern.chars().collect(), text.chars().collect());
    fn at(p: &[char], t: &[char]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some('*') => (0..=t.len()).any(|i| at(&p[1..], &t[i..])),
            Some('?') => !t.is_empty() && at(&p[1..], &t[1..]),
            Some('[') if p.contains(&']') => {
                let Some(&c) = t.first() else { return false };
                let negate = p.get(1) == Some(&'!');
                let start = 1 + usize::from(negate);
                // A `]` right after `[` or `[!` is part of the set.
                let Some(end) = p[start + 1..].iter().position(|&x| x == ']') else {
                    return p[0] == c && at(&p[1..], &t[1..]);
                };
                let set = &p[start..start + 1 + end];
                let mut hit = false;
                let mut i = 0;
                while i < set.len() {
                    if i + 2 < set.len() && set[i + 1] == '-' {
                        hit |= set[i] <= c && c <= set[i + 2];
                        i += 3;
                    } else {
                        hit |= set[i] == c;
                        i += 1;
                    }
                }
                hit != negate && at(&p[start + 2 + end..], &t[1..])
            }
            Some(&c) => t.first() == Some(&c) && at(&p[1..], &t[1..]),
        }
    }
    at(&p, &t)
}

/// One test: its pytest node id within the file (`TestPay::test_refund`), its body, the
/// assertions in it (`queries/python/assertions.scm`) and its ways out (`skips`, below).
pub struct PyTest {
    pub name: String,
    pub body: String,
    /// What it checks itself, and what it calls (`Func`).
    pub func: Func,
    pub skips: usize,
    /// The part of `skips` in the test itself and its decorators.
    pub own_skips: usize,
    /// The part of `skips` that every test of the file counts: module-level skips and marks,
    /// and the skips of the module's functions.
    pub module_skips: usize,
    pub runs: Runs,
    /// The part of `module_skips` in helpers this test can't reach, by name (`helpers`).
    pub idle: Vec<(String, usize)>,
    /// Cases the literal `parametrize` lists around the test make (`literal_cases`).
    pub cases: usize,
    /// Where the values of every `parametrize` around the test come from (`case_sources`).
    pub sources: Vec<CaseSource>,
    /// What the names its own checks compare with are set to.
    pub expected: Vec<Expected>,
    /// Its decorators that can make it fail (`failing_decorators`).
    pub decorators: Vec<String>,
}

/// A module-level skip helper that only the tests mentioning it can reach.
struct Helper {
    name: String,
    skips: usize,
    mentions: Vec<usize>,
}

/// The queries and test definitions one walk of a file needs.
struct Ctx<'a> {
    source: &'a str,
    test_fns: HashSet<usize>,
    /// By definition.
    test_classes: HashMap<usize, Runs>,
    /// Those of them that count inside a function too (`def make(kind): class _T(TestCase)`).
    local_classes: HashSet<usize>,
    /// The classes that test classes inherit from.
    shared: &'a HashMap<String, Users>,
    assertions: &'a Query,
    skips: &'a [Query; 2],
    marks: &'a Query,
    /// Names that hold a skip wherever they're used, with how many: those imported from other
    /// modules (`exported_skips`), and this file's own skip marks and renamed skip functions.
    named: HashMap<String, usize>,
    /// What `pytest` is called here, if something else: `import pytest as pt`.
    pytest_names: HashSet<String>,
    /// Functions that never use their first parameter: as a decorator, one drops the test.
    discards: HashSet<String>,
    /// Module-level `test*` functions aren't tests (a file only unittest finds).
    unittest_only: bool,
    by_hand: bool,
    helpers: Vec<Helper>,
    /// Functions named like assertions that can't fail (`hollow_in`), here or imported.
    hollow: HashSet<String>,
    /// What the names of the module and its classes are set to.
    values: expected::Scope<'a, 'a>,
    own_names: OwnNames<'a>,
    /// This file's functions, already read as helpers.
    code: Option<&'a Code>,
}

/// What the files show about whether a test runs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Runs {
    /// By itself or in its own class.
    #[default]
    Surely,
    /// Only in classes that inherit its class.
    Inherited,
    /// Nothing shows it: `test_classes` isn't sure of its class, the class sits in a function, or
    /// every class that inherits it drops it.
    Unsure,
}

/// One class of a file, with what decides whether it holds tests.
pub struct Class {
    /// The definition's node id in the tree it was read from.
    id: usize,
    pub name: String,
    /// Its bases as written, without type arguments: `Base`, `helper.Base`.
    pub bases: Vec<String>,
    /// It subclasses something named `*TestCase`.
    test_case: bool,
    /// The names of the functions in its body.
    pub methods: Vec<String>,
    /// It has a constructor, its own or an inherited one (`has_constructor`).
    constructor: bool,
    /// The names its body binds, so tests of a base that it doesn't run; not a method that calls
    /// the one it overrides.
    pub dropped: Vec<String>,
    /// `__test__ = False` in its body, or a later `del` of it: it runs nothing itself.
    pub off: bool,
    /// `__test__ = True` in its body.
    pub on: bool,
    /// Nothing it is or holds says that the tests it inherits may not run (`is_plain`).
    pub plain: bool,
}

/// The test classes that inherit one class, taken together.
#[derive(Clone, PartialEq)]
pub struct Users {
    /// One of them is in another file.
    pub elsewhere: bool,
    /// One of them surely runs.
    pub sure: bool,
    /// The tests that each of them drops.
    pub dropped: HashSet<String>,
}

fn classes(found: &[HashMap<String, Node>], source: &str) -> Vec<Class> {
    // By place, so that the last one of a name comes last.
    let mut classes: BTreeMap<usize, Class> = BTreeMap::new();
    let mut scopes: HashMap<usize, Bindings> = HashMap::new();
    for m in found {
        let named = m.get("class");
        let Some(def) = m
            .get("class_node")
            .copied()
            .or(named.and_then(|n| n.parent()))
        else {
            continue;
        };
        let test_case = m.contains_key("class_node");
        if let Some(class) = classes.get_mut(&def.start_byte()) {
            class.test_case |= test_case;
            continue;
        }
        let name = def.child_by_field_name("name");
        let name = name.map_or("", |n| &source[n.byte_range()]);
        let parent = def.parent();
        let decorated = parent.filter(|p| p.kind() == "decorated_definition");
        let whole = decorated.unwrap_or(def);
        let scope = decorated.map_or(parent, |d| d.parent());
        let later = scope.map(|scope| {
            scopes.entry(scope.id()).or_insert_with(|| {
                let mut bindings = Bindings::default();
                bind(scope, &mut bindings, source);
                bindings
            })
        });
        let after = |at: Option<&usize>| at.is_some_and(|at| *at > def.end_byte());
        // `TestCart.test_total = None` after it.
        let mut dropped = dropped(def, source);
        let bound = later.iter().flat_map(|l| &l.bound);
        let of_it = bound.filter_map(|(n, _)| n.strip_prefix(name)?.strip_prefix('.'));
        dropped.extend(of_it.map(str::to_string));
        let class = Class {
            id: def.id(),
            name: name.to_string(),
            bases: bases(def, source),
            test_case,
            methods: methods(def, source),
            constructor: has_constructor(def, source),
            dropped,
            off: flag(def, source).is_some_and(|v| matches!(v, "False" | "None"))
                || later.as_ref().is_some_and(|l| after(l.deleted.get(name))),
            on: flag(def, source) == Some("True"),
            plain: !later.as_ref().is_some_and(|l| after(l.bound.get(name)))
                && scope.is_some_and(unconditional)
                && is_plain(def, whole, source),
        };
        classes.insert(def.start_byte(), class);
    }
    let mut classes: Vec<Class> = classes.into_values().collect();
    // A constructor is inherited too.
    loop {
        let built: HashSet<String> = classes
            .iter()
            .filter(|c| c.constructor)
            .map(|c| c.name.clone())
            .collect();
        let mut changed = false;
        for c in classes.iter_mut().filter(|c| !c.constructor) {
            c.constructor = c.bases.iter().any(|b| built.contains(b));
            changed |= c.constructor;
        }
        if !changed {
            return classes;
        }
    }
}

/// The statements of a class's body, each with the function in it if it defines one.
fn members<'t>(class: Node<'t>) -> Vec<(Node<'t>, Option<Node<'t>>)> {
    let Some(body) = class.child_by_field_name("body") else {
        return Vec::new();
    };
    let member = |statement: Node<'t>| {
        let def = match statement.kind() {
            "decorated_definition" => statement.child_by_field_name("definition"),
            _ => Some(statement),
        };
        let function = def.filter(|d| d.kind() == "function_definition");
        (statement, function)
    };
    body.named_children(&mut body.walk()).map(member).collect()
}

/// What a class's body sets `__test__` to.
fn flag<'s>(class: Node, source: &'s str) -> Option<&'s str> {
    let assigned = |(statement, _): (Node, _)| {
        let assignment = statement.named_child(0)?;
        let left = assignment.child_by_field_name("left")?;
        let right = assignment.child_by_field_name("right")?;
        (&source[left.byte_range()] == "__test__").then(|| &source[right.byte_range()])
    };
    members(class).into_iter().rev().find_map(assigned)
}

fn dropped(class: Node, source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (statement, function) in members(class) {
        if let Some(name) = function.and_then(|f| f.child_by_field_name("name")) {
            let name = &source[name.byte_range()];
            let text = &source[statement.byte_range()];
            if !text.contains("super(") && !text.contains(&format!(".{name}(")) {
                names.push(name.to_string());
            }
            continue;
        }
        // `test_a = test_b = None`
        let mut next = statement.named_child(0);
        while let Some(assignment) = next.filter(|a| a.kind() == "assignment") {
            if let Some(left) = assignment.child_by_field_name("left") {
                let parts = source[left.byte_range()].split(',');
                names.extend(parts.map(|name| name.trim().to_string()));
            }
            next = assignment.child_by_field_name("right");
        }
    }
    names
}

/// Whether a class that inherits tests surely runs them, by itself: nothing that skips in its
/// decorators, attributes or setup, and no `__test__` that isn't `True` or `False`.
fn is_plain(class: Node, whole: Node, source: &str) -> bool {
    let own = |function: Node| {
        let name = function.child_by_field_name("name");
        name.is_some_and(|n| source[n.byte_range()].starts_with("test"))
    };
    let decorators = &source[whole.start_byte()..class.start_byte()];
    let skips = may_skip(decorators)
        || members(class)
            .iter()
            .filter(|(_, function)| !function.is_some_and(own))
            .any(|(statement, _)| may_skip(&source[statement.byte_range()]));
    !skips && matches!(flag(class, source), None | Some("True" | "False" | "None"))
}

/// Whether what stands in this scope is always there: no function or condition around it.
fn unconditional(scope: Node) -> bool {
    std::iter::successors(Some(scope), Node::parent)
        .all(|n| matches!(n.kind(), "module" | "block" | "class_definition"))
}

/// Where a scope last gives each name (or its `__test__`) a value, and where it last deletes it.
#[derive(Default)]
struct Bindings<'s> {
    bound: HashMap<&'s str, usize>,
    deleted: HashMap<&'s str, usize>,
}

/// Collects those of a statement and of the ones under its conditions, in order.
fn bind<'s>(node: Node, out: &mut Bindings<'s>, source: &'s str) {
    let names = |n: Node| source[n.byte_range()].split(',').map(str::trim);
    for child in node.named_children(&mut node.walk()) {
        let at = child.start_byte();
        match child.kind() {
            "function_definition" | "class_definition" => {
                let name = child.child_by_field_name("name");
                out.bound
                    .extend(name.into_iter().flat_map(names).map(|n| (n, at)));
                continue;
            }
            "assignment" => {
                let left = child
                    .child_by_field_name("left")
                    .into_iter()
                    .flat_map(names);
                let left = left.map(|n| n.strip_suffix(".__test__").unwrap_or(n));
                out.bound.extend(left.map(|n| (n, at)));
            }
            "delete_statement" => {
                let gone = names(child).map(|n| n.trim_start_matches("del").trim());
                out.deleted.extend(gone.map(|n| (n, at)));
            }
            "call" | "dictionary" | "list" | "set" | "string" | "tuple" => continue,
            _ => {}
        }
        bind(child, out, source);
    }
}

/// The test classes among `classes`, as the ids of their definitions and as names: pytest's
/// `python_classes`, unittest `TestCase` subclasses, and a subclass of one in the same file
/// or of a name in `base_classes`, however deep the chain. The value says whether it surely is
/// one: a base from an installed package can't be read.
fn test_classes(
    classes: &[Class],
    pytest: &Names,
    base_classes: &HashMap<String, bool>,
) -> (HashMap<usize, bool>, HashMap<String, bool>) {
    let mut ids = HashMap::new();
    let mut names = base_classes.clone();
    let own: HashSet<&str> = classes.iter().map(|c| c.name.as_str()).collect();
    for c in classes {
        if c.test_case || (!pytest.unittest_only && pytest.class(&c.name) && !c.constructor) {
            let sure = c.test_case || !pytest.by_hand;
            ids.insert(c.id, sure);
            names.insert(c.name.clone(), sure);
        }
    }
    loop {
        let mut changed = false;
        for c in classes {
            let known = |b: &String| {
                // `class TestCard(Shared.Cases)`, with `class Cases` inside `class Shared`.
                let nested = b.split_once('.').filter(|(outer, _)| own.contains(outer));
                names.get(b).max(nested.and_then(|_| names.get(last(b))))
            };
            let Some(&sure) = c.bases.iter().filter_map(known).max() else {
                continue;
            };
            if ids.get(&c.id) < Some(&sure) {
                ids.insert(c.id, sure);
                let named = names.entry(c.name.clone()).or_default();
                *named |= sure;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (ids, names)
}

/// The last part of a dotted name.
pub fn last(dotted: &str) -> &str {
    dotted.rsplit('.').next().unwrap_or(dotted)
}

/// The assertions every `unittest.TestCase` has.
pub const UNITTEST_ASSERTIONS: &[&str] = &[
    "assertAlmostEqual",
    "assertCountEqual",
    "assertDictEqual",
    "assertEqual",
    "assertFalse",
    "assertGreater",
    "assertGreaterEqual",
    "assertIn",
    "assertIs",
    "assertIsInstance",
    "assertIsNone",
    "assertIsNot",
    "assertIsNotNone",
    "assertLess",
    "assertLessEqual",
    "assertListEqual",
    "assertLogs",
    "assertMultiLineEqual",
    "assertNoLogs",
    "assertNotAlmostEqual",
    "assertNotEqual",
    "assertNotIn",
    "assertNotIsInstance",
    "assertNotRegex",
    "assertRaises",
    "assertRaisesRegex",
    "assertRegex",
    "assertSequenceEqual",
    "assertSetEqual",
    "assertTrue",
    "assertTupleEqual",
    "assertWarns",
    "assertWarnsRegex",
    "fail",
];

/// pytest skips a class named like a test class that defines `__init__` or `__new__` (it
/// can't build one to run its methods), or gets one from `@dataclass`; a `TestCase` subclass is
/// still run, so only the name-based path asks this.
fn has_constructor(class: Node, source: &str) -> bool {
    let built = |m: &String| matches!(m.as_str(), "__init__" | "__new__");
    source.contains("dataclass")
        && decorators(class, source)
            .iter()
            .any(|d| matches!(*d, "dataclass" | "dataclasses.dataclass"))
        || methods(class, source).iter().any(built)
}

fn bases(class: Node, source: &str) -> Vec<String> {
    let Some(list) = class.child_by_field_name("superclasses") else {
        return Vec::new();
    };
    list.named_children(&mut list.walk())
        .filter_map(|base| match base.kind() {
            // `StoreTests[MemoryStore]`
            "subscript" => base.child_by_field_name("value"),
            _ => Some(base),
        })
        .filter(|base| matches!(base.kind(), "identifier" | "attribute"))
        .map(|base| source[base.byte_range()].to_string())
        .collect()
}

fn methods(class: Node, source: &str) -> Vec<String> {
    let Some(body) = class.child_by_field_name("body") else {
        return Vec::new();
    };
    body.children(&mut body.walk())
        .filter_map(|stmt| match stmt.kind() {
            "decorated_definition" => stmt.child_by_field_name("definition"),
            _ => Some(stmt),
        })
        .filter(|d| d.kind() == "function_definition")
        .filter_map(|d| d.child_by_field_name("name"))
        .map(|n| source[n.byte_range()].to_string())
        .collect()
}

/// The names of a definition's decorators, without their arguments: `pytest.fixture`.
pub(crate) fn decorators<'s>(def: Node, source: &'s str) -> Vec<&'s str> {
    let Some(wrapper) = def.parent().filter(|p| p.kind() == "decorated_definition") else {
        return Vec::new();
    };
    let mut cursor = wrapper.walk();
    wrapper
        .named_children(&mut cursor)
        .filter(|d| d.kind() == "decorator")
        .map(|d| {
            let text = source[d.byte_range()].trim_start_matches('@');
            text.split('(').next().unwrap_or(text).trim()
        })
        .collect()
}

/// What the checks ask of a module that other files import. It is parsed at most once, and only
/// when an answer needs more than a look at the text (ADR 0041).
pub struct Module {
    pub source: String,
    parsed: OnceLock<Result<Facts, String>>,
    code: OnceLock<Result<Code, String>>,
    mentioned: OnceLock<Vec<(String, Vec<String>)>>,
    may_skip: OnceLock<bool>,
}

/// What one parse of a module finds.
struct Facts {
    imports: Vec<Import>,
    /// Where each name last gets a value that is sure to replace an earlier one (`rebound`).
    rebound: HashMap<String, usize>,
    skips: HashMap<String, usize>,
    hollow: HashSet<String>,
    classes: Vec<Class>,
}

/// Every name `queries/python/skips.scm`, `raises.scm` and `marks.scm` look for: a module without any of
/// them holds no skip.
const SKIP_WORDS: [&str; 16] = [
    "skip",
    "skipif",
    "skipIf",
    "skipUnless",
    "skipTest",
    "SkipTest",
    "addSkip",
    "addExpectedFailure",
    "Skipped",
    "importorskip",
    "xfail",
    "expectedFailure",
    "exit",
    "_exit",
    "SystemExit",
    "parametrize",
];

impl Module {
    fn read(source: &str) -> Result<Facts, String> {
        Module::read_tree(parse(source)?.root_node(), source)
    }

    fn read_tree(root: Node, source: &str) -> Result<Facts, String> {
        let assertions = ASSERTIONS.as_ref().map_err(|e| e.clone())?;
        let mut facts = Facts {
            imports: imports(root, source),
            rebound: rebound(root, source),
            skips: HashMap::new(),
            hollow: HashSet::new(),
            classes: classes(&class_matches(root, source)?, source),
        };
        if may_skip(source) {
            let [calls, marks] = exported_skips(root, source)?;
            facts.skips = calls;
            facts.skips.extend(marks);
        }
        if may_be_hollow(source) {
            facts.hollow = hollow_in(root, source, assertions);
        }
        Ok(facts)
    }

    /// None if it won't parse: it then fails the test run on import anyway.
    fn facts(&self) -> Option<&Facts> {
        self.parsed
            .get_or_init(|| Module::read(&self.source))
            .as_ref()
            .ok()
    }

    /// `facts`, but without a parse if its text fails `may`. The text is searched only while it
    /// isn't parsed: a test's every call to a helper asks.
    fn facts_if(&self, may: fn(&str) -> bool) -> Option<&Facts> {
        if self.parsed.get().is_none() && !may(&self.source) {
            return None;
        }
        self.facts()
    }

    pub fn parses(&self) -> bool {
        self.facts().is_some()
    }

    pub fn imports(&self) -> &[Import] {
        self.facts().map_or(&[], |f| &f.imports)
    }

    pub fn classes(&self) -> &[Class] {
        self.facts().map_or(&[], |f| &f.classes)
    }

    pub fn defines_class(&self, name: &str) -> bool {
        self.classes().iter().any(|c| c.name == name)
    }

    /// Its classes with test methods, own or inherited here, that no test class of its own surely
    /// runs, so whether they hold tests depends on the files that import them.
    pub fn loose_classes(&self, pytest: &Names) -> impl Iterator<Item = &String> {
        let classes = self.classes();
        let (_, names) = match pytest.shared_only {
            true => Default::default(),
            false => test_classes(classes, pytest, &HashMap::new()),
        };
        let runs = |c: &&Class| names.get(&c.name) == Some(&true) && !c.off && c.plain;
        let mut used: HashSet<&str> = classes.iter().filter(runs).map(|c| &*c.name).collect();
        let tests = |c: &&Class| c.methods.iter().any(|m| pytest.function(m));
        let mut holds: HashSet<&str> = classes.iter().filter(tests).map(|c| &*c.name).collect();
        loop {
            let before = used.len() + holds.len();
            for class in classes {
                let mut bases = class.bases.iter().map(|b| last(b));
                if used.contains(&*class.name) {
                    used.extend(bases.clone());
                }
                if bases.any(|b| holds.contains(b)) {
                    holds.insert(&class.name);
                }
            }
            if used.len() + holds.len() == before {
                break;
            }
        }
        // A test class counts without a user.
        let loose = classes.iter().map(|c| &c.name);
        loose.filter(move |n| {
            holds.contains(&***n) && !used.contains(&***n) && names.get(*n) != Some(&true)
        })
    }

    /// Whether its text names a skip at all, or something that can take a test away.
    pub fn may_skip(&self) -> bool {
        *self.may_skip.get_or_init(|| may_skip(&self.source))
            || ["attr(", "def run(", "def __call__(", "_callTestMethod"]
                .iter()
                .any(|word| self.source.contains(word))
    }

    /// The skips each name it defines holds (`exported_skips`).
    pub fn skips(&self) -> impl Iterator<Item = (&String, &usize)> {
        // Asked for every import on the way to a skip, so the text is searched only once.
        let may = *self.may_skip.get_or_init(|| may_skip(&self.source));
        let facts = may.then(|| self.facts()).flatten();
        facts.into_iter().flat_map(|f| &f.skips)
    }

    /// Its imports that can still give `name` when it is done loading: not one that a later
    /// `def need` or `from clean import need` replaces.
    pub fn imports_left<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Import> {
        let replaced = self.facts().and_then(|f| f.rebound.get(name)).copied();
        self.imports()
            .iter()
            .filter(move |i| replaced.is_none_or(|at| i.at >= at))
    }

    /// Where it may have `name` from, as (module, name there), read off the text to save a parse.
    pub fn may_come_from<'a>(&'a self, name: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
        let imports = self
            .mentioned
            .get_or_init(|| mentioned_imports(&self.source));
        imports.iter().flat_map(move |(module, words)| {
            let found = words
                .iter()
                .enumerate()
                .filter_map(move |(i, word)| match word.as_str() {
                    "*" => Some(name),
                    w if w != name => None,
                    _ if i > 1 && words[i - 1] == "as" => Some(words[i - 2].as_str()),
                    _ => Some(name),
                });
            found.map(|theirs| (module.as_str(), theirs))
        })
    }

    /// Its assertion functions that check nothing (`hollow_in`).
    pub fn hollow(&self) -> impl Iterator<Item = &String> {
        let facts = self.facts_if(may_be_hollow);
        facts.into_iter().flat_map(|f| &f.hollow)
    }

    /// Its functions and classes, for the tests that call them. Not read with the rest, since few
    /// modules are asked for it, and keeping every tree for later would take too much memory.
    pub fn code(&self) -> Option<&Code> {
        let read = || self.read_code(parse(&self.source)?.root_node());
        self.code.get_or_init(read).as_ref().ok()
    }

    fn read_code(&self, root: Node) -> Result<Code, String> {
        // The rest from the same parse, if nothing asked for it yet.
        self.parsed
            .get_or_init(|| Module::read_tree(root, &self.source));
        code(root, &self.source)
    }

    /// Whether every file that imports from it reads the same with `other` in its place: the same
    /// skips, hollow assertions, classes and base class imports. Not enough for test code, whose
    /// functions are followed too (`code`).
    pub fn same_for_importers(&self, other: &Module) -> bool {
        let (Some(a), Some(b)) = (self.facts(), other.facts()) else {
            return false;
        };
        let classes = |f: &Facts| {
            let mut all: Vec<_> = f
                .classes
                .iter()
                .map(|c| {
                    let bases: BTreeSet<String> = c.bases.iter().cloned().collect();
                    (c.name.clone(), bases, c.test_case, c.constructor)
                })
                .collect();
            all.sort();
            all
        };
        let bases = |m: &Module| -> BTreeSet<(String, String, String)> {
            m.base_imports(true)
                .map(|i| (i.module.clone(), i.name.clone(), i.local.clone()))
                .collect()
        };
        a.skips == b.skips
            && a.hollow == b.hollow
            && classes(a) == classes(b)
            && bases(self) == bases(other)
    }

    /// The names of the test classes it defines, for the files that import them as base
    /// classes; `base_classes` are the test classes it imports in turn.
    pub fn test_class_names(
        &self,
        pytest: &Names,
        base_classes: &HashMap<String, bool>,
    ) -> HashMap<String, bool> {
        self.facts().map_or(HashMap::new(), |f| {
            test_classes(&f.classes, pytest, base_classes).1
        })
    }

    /// The imports that can make one of its classes a test class: a name used as a base
    /// (`class MigrateTests(MigrationTestBase)`), a module with one in it (`helper.Base`), and
    /// `*` if `star`.
    pub fn base_imports(&self, star: bool) -> impl Iterator<Item = &Import> {
        let bases: HashSet<&String> = self.classes().iter().flat_map(|c| &c.bases).collect();
        self.imports()
            .iter()
            .filter(move |i| match i.name.as_str() {
                "*" => star,
                _ => bases.iter().any(|b| in_import(b, &i.local)),
            })
    }
}

/// Whether `name` is what `skipTest()` and `pytest.skip()` raise.
pub fn skip_exception(name: &str) -> bool {
    name.ends_with("skip.Exception") || matches!(last(name), "SkipTest" | "Skipped")
}

fn may_skip(source: &str) -> bool {
    SKIP_WORDS.iter().any(|w| !mentions(source, w).is_empty())
}

/// Whether the module comes with Python: a class with a base from one holds tests only if that is
/// a `TestCase`.
pub fn in_standard_library(module: &str) -> bool {
    const MODULES: &str = " abc argparse array ast asyncio base64 bdb bisect builtins bz2 calendar \
        cmd code codecs collections concurrent configparser contextlib contextvars copy csv ctypes \
        dataclasses datetime decimal dis distutils doctest email encodings enum fractions ftplib \
        functools gettext graphlib gzip hashlib heapq hmac html http imaplib importlib inspect io \
        ipaddress itertools json logging lzma mailbox math multiprocessing numbers operator optparse \
        os pathlib pdb pickle pickletools pkgutil platform poplib pprint queue random re sched \
        selectors shelve shlex shutil signal smtplib socket socketserver sqlite3 ssl statistics \
        string struct subprocess symtable sys tarfile telnetlib tempfile textwrap threading time \
        tkinter tokenize tomllib trace traceback tracemalloc turtle types typing unittest urllib \
        uuid warnings wave weakref wsgiref xml xmlrpc zipfile zipimport zoneinfo ";
    let top = module.split('.').next().unwrap_or(module);
    MODULES.split_whitespace().any(|m| m == top)
}

/// Whether `base` is the name `local`, or one in the module `local`.
pub fn in_import(base: &str, local: &str) -> bool {
    base.strip_prefix(local)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// Whether it defines a function named like an assertion (`hollow_in`).
fn may_be_hollow(source: &str) -> bool {
    source.split("def").skip(1).any(|rest| {
        let name = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '\\');
        name.starts_with("assert") || name.starts_with("fail")
    })
}

/// Every module asked for so far, by its text: a test file's imports lead to the same modules
/// again and again, and parsing is most of a run.
static MODULES: LazyLock<Mutex<HashMap<String, Arc<Module>>>> = LazyLock::new(Default::default);

pub fn module(source: &str) -> Arc<Module> {
    let mut seen = MODULES.lock().expect("a lookup panicked");
    if let Some(module) = seen.get(source) {
        return module.clone();
    }
    let module = Arc::new(Module {
        source: source.to_string(),
        parsed: OnceLock::new(),
        code: OnceLock::new(),
        mentioned: OnceLock::new(),
        may_skip: OnceLock::new(),
    });
    seen.insert(source.to_string(), module.clone());
    module
}

/// Parses these modules on every core, so asking them something later is quick.
pub fn parse_all<'a>(modules: impl Iterator<Item = &'a Arc<Module>>) {
    crate::on_every_core(&biggest_first(modules), |m| m.parses());
}

/// The same for those whose `skips` or `hollow` has to parse them.
pub fn parse_weakening<'a>(modules: impl Iterator<Item = &'a Arc<Module>>) {
    crate::on_every_core(&biggest_first(modules), |m| {
        (may_skip(&m.source) || may_be_hollow(&m.source)) && m.parses()
    });
}

/// `Module::code` of these modules, read on every core.
pub fn read_code<'a>(modules: impl Iterator<Item = &'a Arc<Module>>) {
    crate::on_every_core(&biggest_first(modules), |m| m.code().is_some());
}

/// Each module once, since a core that asks for one being parsed can only wait.
fn biggest_first<'a>(modules: impl Iterator<Item = &'a Arc<Module>>) -> Vec<&'a Arc<Module>> {
    let mut modules: Vec<_> = modules.collect();
    modules.sort_by_key(|m| (std::cmp::Reverse(m.source.len()), Arc::as_ptr(m)));
    modules.dedup_by_key(|m| Arc::as_ptr(m));
    modules
}

/// The tests in one Python test file: `test*` functions at module level or in test classes,
/// nested classes included, as pytest and unittest collect them. A function inside another
/// function is never a test. Any syntax error is an `Err` (ADR 0001).
/// `pytest` says which functions and classes pytest collects; `imported` maps each name the
/// file imports to the skips it holds in its own module, and `base_classes` holds the names it
/// imports that are test classes there, so a subclass of one is a test class too.
/// `imported_hollow` holds the names it imports that are `hollow_in` in their module, and
/// `shared` its own classes that a test class inherits, here or in another file: their tests run
/// there, so they count here, once.
pub fn tests(
    source: &str,
    pytest: &Names,
    imported: &HashMap<String, usize>,
    base_classes: &HashMap<String, bool>,
    imported_hollow: &HashSet<String>,
    shared: &HashMap<String, Users>,
) -> Result<Vec<PyTest>, String> {
    let tree = parse(source)?;
    let root = tree.root_node();
    // The rules ask for it next, and one parse answers both.
    let module = module(source);
    let code = module.code.get_or_init(|| module.read_code(root));
    let query = TESTS.as_ref().map_err(|e| e.clone())?;
    let mut defs = Vec::new();
    functions(root, source, &mut defs);
    let mut test_fns = HashSet::new();
    // Looking up a node's decorators is slow, and most files hold none of these.
    let may_replace = ["fixture", "property"].iter().any(|w| source.contains(w));
    for m in defs.iter().flat_map(|d| matches_at(query, *d, source)) {
        if let Some(name) = m.get("name")
            && pytest.function(&source[name.byte_range()])
            && let Some(def) = name.parent()
            // Neither pytest nor unittest runs one of these, whatever its name.
            && !(may_replace && decorators(def, source).iter().any(|d| {
                let last = d.rsplit('.').next().unwrap_or(d);
                matches!(last, "fixture" | "yield_fixture" | "property" | "cached_property")
            }))
        {
            test_fns.insert(def.id());
        }
    }
    let classes = classes(&class_matches(root, source)?, source);
    let (mut all_classes, mut local_classes) = (HashMap::new(), HashMap::new());
    if !pytest.shared_only {
        (all_classes, _) = test_classes(&classes, pytest, base_classes);
        (local_classes, _) = test_classes(&classes, pytest, &HashMap::new());
    }
    let runs = |sure: bool, by| if sure { by } else { Runs::Unsure };
    let own = all_classes.into_iter();
    let mut all_classes: HashMap<usize, Runs> = own
        .map(|(id, sure)| (id, runs(sure, Runs::Surely)))
        .collect();
    for class in &classes {
        if let Some(users) = shared.get(&class.name) {
            let of_class = all_classes.entry(class.id).or_insert(Runs::Unsure);
            *of_class = (*of_class).min(runs(users.sure, Runs::Inherited));
        }
    }
    let assertions = ASSERTIONS.as_ref().map_err(|e| e.clone())?;
    let mut hollow = hollow_in(root, source, assertions);
    hollow.extend(imported_hollow.iter().cloned());
    let mut named = imported.clone();
    named.extend(exported_skips(root, source)?[1].clone());
    let mut pytest_names = HashSet::new();
    for import in imports(root, source) {
        match (import.module.as_str(), import.name.as_str()) {
            ("pytest", "") if import.local != "pytest" => {
                pytest_names.insert(import.local);
            }
            // `from pytest import skip as later`; under its own name the queries find it.
            ("pytest" | "unittest" | "_pytest.outcomes", name)
                if import.local != name && SKIP_WORDS.contains(&name) =>
            {
                named.insert(import.local, 1);
            }
            _ => {}
        }
    }
    let mut ctx = Ctx {
        source,
        test_fns,
        test_classes: all_classes,
        local_classes: local_classes.into_keys().collect(),
        shared,
        assertions,
        skips: SKIPS.as_ref().map_err(|e| e.clone())?,
        marks: MARKS.as_ref().map_err(|e| e.clone())?,
        named,
        pytest_names,
        discards: discards(root, source),
        unittest_only: pytest.unittest_only,
        by_hand: pytest.by_hand,
        helpers: Vec::new(),
        hollow,
        values: expected::Scope::new(root, source),
        own_names: OwnNames::new(root, source),
        code: code.as_ref().ok(),
    };
    ctx.helpers = helpers(root, &ctx);
    let mut tests = Vec::new();
    // A module this one imports that skips as it loads takes this one with it.
    let inherited = imported.get(WHOLE_MODULE).copied().unwrap_or(0);
    let module_skips = walk(
        root,
        "",
        None,
        Runs::Surely,
        (inherited, 1, &[]),
        &ctx,
        &mut tests,
    );
    for test in &mut tests {
        test.module_skips = module_skips;
    }
    Ok(tests)
}

/// Where `name` stands as a whole word in `source`, in code, strings and comments alike.
pub fn mentions(source: &str, name: &str) -> Vec<usize> {
    // Far quicker than `match_indices`, and most searches find nothing.
    if !source.contains(name) {
        return Vec::new();
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    source
        .match_indices(name)
        .map(|(at, _)| at)
        .filter(|&at| !source[..at].ends_with(word) && !source[at + name.len()..].starts_with(word))
        .collect()
}

/// Whether `name` stands in `source` anywhere but on a line of comment.
pub fn names(source: &str, name: &str) -> bool {
    let line = |at: usize| source[..at].rsplit('\n').next().unwrap_or("");
    let mut places = mentions(source, name).into_iter();
    places.any(|at| !line(at).trim_start().starts_with('#'))
}

/// The module's skip helpers that can't act on a test that doesn't mention them: an undecorated
/// function nothing calls by name for us (not `setup_module`, a `pytest_*` hook or a dunder). Every mention outside the definition must
/// be in a test, and nothing else in the file may mention that test, or it could be reached through
/// it. Anything less sure isn't listed, so it counts for every test (ADR 0028).
fn helpers(root: Node, ctx: &Ctx) -> Vec<Helper> {
    let source = ctx.source;
    let text = |node: Node| &source[node.byte_range()];
    let mut statements = Vec::new();
    flatten(root, source, 0, &mut statements);
    let mut found: Vec<(Node, &str, usize)> = Vec::new();
    let mut marks: Vec<&str> = Vec::new();
    for (statement, _) in statements {
        if statement.kind() == "function_definition" && !ctx.test_fns.contains(&statement.id()) {
            let (Some(name), Some(body)) = (
                statement.child_by_field_name("name").map(text),
                statement.child_by_field_name("body"),
            ) else {
                continue;
            };
            let called_for_us = ["setup", "setUp", "teardown", "tearDown", "pytest_", "__"]
                .iter()
                .any(|p| name.starts_with(p))
                || name == "load_tests";
            if !called_for_us {
                let skips = skip_calls(ctx.skips, body, source) + named_uses(body, ctx);
                found.push((statement, name, skips));
            }
        } else if let Some((name, value)) = assigned(statement, source)
            && plain_mark(value, ctx)
        {
            marks.push(name);
        }
    }
    found.retain(|(_, _, skips)| *skips > 0);
    if found.is_empty() {
        return Vec::new();
    }

    // Each test definition with its decorators, and whether only pytest can run it: just marks
    // on it (a fixture can be named `test_x` too), and its name stands nowhere else.
    let mut defs = Vec::new();
    functions(root, source, &mut defs);
    let tests: Vec<std::ops::Range<usize>> = defs
        .iter()
        .filter(|d| ctx.test_fns.contains(&d.id()))
        .filter_map(|d| {
            let whole = d
                .parent()
                .filter(|p| p.kind() == "decorated_definition")
                .unwrap_or(*d);
            let only_marks = whole
                .named_children(&mut whole.walk())
                .filter(|c| c.kind() == "decorator")
                .all(|c| {
                    let mark = text(c).trim_start_matches('@');
                    mark.starts_with("pytest.mark.") || marks.contains(&mark)
                });
            let name = d.child_by_field_name("name").map(text)?;
            (only_marks && mentions(source, name).len() == 1).then(|| whole.byte_range())
        })
        .collect();
    found
        .into_iter()
        .filter_map(|(node, name, skips)| {
            let mut at = mentions(source, name);
            at.retain(|m| !node.byte_range().contains(m));
            let confined = at.iter().all(|m| tests.iter().any(|t| t.contains(m)));
            confined.then(|| Helper {
                name: name.to_string(),
                skips,
                mentions: at,
            })
        })
        .collect()
}

/// A skip mark kept for later and nothing more, so it acts only where its name is used
/// (`named_uses`): `pytest.mark.skipif(...)`, `unittest.skip("...")`, `pytest.mark.xfail`. Not
/// `pytest.mark.skip(test_x)`, which marks `test_x` itself: one argument that may be a function.
fn plain_mark(value: Node, ctx: &Ctx) -> bool {
    let mark = match value.kind() {
        "call" => value.child_by_field_name("function"),
        _ => Some(value),
    };
    let args: Vec<Node> = value
        .child_by_field_name("arguments")
        .map_or(Vec::new(), |a| a.named_children(&mut a.walk()).collect());
    let marks_it = matches!(args.as_slice(), [a] if !matches!(
        a.kind(),
        "keyword_argument" | "string" | "comparison_operator" | "not_operator" | "boolean_operator"
    ));
    mark.is_some_and(|m| matches!(m.kind(), "identifier" | "attribute"))
        && !marks_it
        && mark.is_some_and(|m| skip_marks(ctx.marks, m, ctx.source) == 1)
        && skip_marks(ctx.marks, value, ctx.source) == 1
        && skip_calls(ctx.skips, value, ctx.source) == 0
        && named_uses(value, ctx) == 0
}

/// The module-level functions that never use their first parameter (`def quiet(f): return
/// lambda: None`).
fn discards(root: Node, source: &str) -> HashSet<String> {
    let mut statements = Vec::new();
    flatten(root, source, 0, &mut statements);
    let text = |n: Node| source[n.byte_range()].to_string();
    statements
        .into_iter()
        .filter(|(s, _)| s.kind() == "function_definition")
        .filter_map(|(def, _)| {
            let params = def.child_by_field_name("parameters")?;
            let first = params.named_child(0).filter(|p| p.kind() == "identifier")?;
            let body = def.child_by_field_name("body")?;
            let unused = mentions(&text(body), &text(first)).is_empty();
            unused.then(|| text(def.child_by_field_name("name").unwrap_or(def)))
        })
        .collect()
}

/// Collects the tests among `scope`'s statements, going into test classes only. A test's
/// skips are its own (skip calls, `return`s, skip marks) plus those of every scope around
/// it: skip marks on its classes, `pytestmark`, skip calls in a setup function or fixture
/// there, and one for each `if`, `elif`, `else` or `except` it sits under, since it may not
/// be defined at all. `__test__ = False` switches a whole scope off, so its tests are gone; in a
/// class others inherit it's a skip, since they can switch it back on.
/// Returns the skips every test in the scope counts.
fn walk<'a>(
    scope: Node<'a>,
    prefix: &str,
    shared: Option<&Users>,
    runs: Runs,
    (inherited, inherited_cases, inherited_sources): (usize, usize, &[CaseSource]),
    ctx: &Ctx<'a>,
    tests: &mut Vec<PyTest>,
) -> usize {
    let source = ctx.source;
    let text = |node: Node| source[node.byte_range()].to_string();
    let mut statements = Vec::new();
    flatten(scope, source, 0, &mut statements);
    let mut scope_skips = inherited;
    let mut scope_cases = inherited_cases;
    let mut scope_sources = inherited_sources.to_vec();
    // Every name bound in the scope, in order: defs, assignments, `del`, `x.__test__ = ...`.
    let mut bindings: Vec<(usize, String)> = Vec::new();
    // `del Base` after the classes that inherit it takes nothing from them.
    let mut deleted: Vec<(usize, String)> = Vec::new();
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
                    // `pytest.mark.skip(test_x)` marks the test in place.
                    if text(statement).contains("mark.") {
                        scope_skips += matches(ctx.marks, statement, source).len();
                    }
                    scope_skips += named_uses(statement, ctx) + strips(statement, source, false);
                    continue;
                };
                let (Some(left), right) = (
                    assignment.child_by_field_name("left"),
                    assignment.child_by_field_name("right"),
                ) else {
                    continue;
                };
                let on = right.is_some_and(|r| text(r) == "True");
                scope_skips += usize::from(failure_is_skip(statement, source));
                // `pytestmark = pytest.mark.skip`. A mark kept for later counts where it's used.
                let kept = prefix.is_empty()
                    && left.kind() == "identifier"
                    && text(left) != "pytestmark"
                    && right.is_some_and(|r| plain_mark(r, ctx));
                scope_skips += right
                    .filter(|_| !kept)
                    .map_or(0, |r| skip_marks(ctx.marks, r, source) + named_uses(r, ctx));
                match left.kind() {
                    "identifier" if text(left) == "__test__" && !on => {
                        // `__test__ = is_installed("pandas")` runs sometimes.
                        let computed = right.is_some_and(|r| {
                            !matches!(r.kind(), "false" | "none" | "integer" | "string")
                        });
                        if !computed && shared.is_none() {
                            return scope_skips;
                        }
                        scope_skips += 1;
                    }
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
                    } else if target.kind() == "attribute" {
                        // `del PayMixin.test_b`
                        deleted.push((i, text(target)));
                        target.child_by_field_name("object").into_iter().collect()
                    } else {
                        target.named_children(&mut inner).collect()
                    };
                    deleted.extend(
                        names
                            .into_iter()
                            .filter(|n| n.kind() == "identifier")
                            .map(|n| (i, text(n))),
                    );
                }
            }
            "raise_statement" => scope_skips += skip_calls(ctx.skips, statement, source),
            // `for t in [test_a, test_b]: later(t)`
            "for_statement" | "while_statement" => {
                scope_skips += named_uses(statement, ctx) + strips(statement, source, false);
            }
            _ => {}
        }
    }
    // A skip in setUp, setup_method, an autouse fixture or a helper here can stop every test.
    for (_, def, wrapper, name, _) in &defs {
        // `@skipUnless(...)` on a setUp skips every test it runs for.
        if name.to_lowercase().contains("setup") && !ctx.test_fns.contains(&def.id()) {
            scope_skips += decorator_marks(*wrapper, ctx);
        }
        if def.kind() == "function_definition"
            && !ctx.test_fns.contains(&def.id())
            && let Some(body) = def.child_by_field_name("body")
        {
            scope_skips += skip_calls(ctx.skips, body, source)
                + named_uses(body, ctx)
                + unrun(*def, body, source);
            // `metafunc.parametrize(...)` in `pytest_generate_tests` sets the cases of the tests here.
            scope_cases = scope_cases.saturating_mul(literal_cases(body, source));
            scope_sources.extend(case_sources(body, true, source));
        }
    }
    for (i, def, wrapper, name, conditions) in &defs {
        // A later def, assignment or `del` of the name replaces this one: pytest sees only that.
        let later = |all: &[(usize, String)]| all.iter().any(|(j, n)| j > i && n == name);
        let users = (def.kind() == "class_definition").then_some(name);
        let users = users.and_then(|name| ctx.shared.get(name));
        if later(&bindings) || users.is_none() && later(&deleted) {
            continue;
        }
        let def = *def;
        let marks = decorator_marks(*wrapper, ctx);
        let around = scope_skips + conditions + marks;
        let mut cursor = wrapper.walk();
        let cases = wrapper
            .named_children(&mut cursor)
            .filter(|d| d.kind() == "decorator")
            .map(|d| literal_cases(d, source))
            .fold(scope_cases, usize::saturating_mul);
        let mut sources = scope_sources.clone();
        for decorator in wrapper.named_children(&mut wrapper.walk()) {
            if decorator.kind() == "decorator" {
                sources.extend(case_sources(decorator, false, source));
            }
        }
        if ctx.test_fns.contains(&def.id()) && !(ctx.unittest_only && prefix.is_empty()) {
            let body = def.child_by_field_name("body");
            let func = body.map_or_else(Func::default, |b| {
                let id = format!("{prefix}{name}");
                let read = ctx.code.and_then(|c| c.functions.get(&id));
                // Reading a function is most of the work on a test file, so not twice (ADR 0059).
                match read.filter(|f| f.same_as_test == Some(b.start_byte())) {
                    Some(f) if ctx.hollow.is_empty() => Func {
                        text: source[def.byte_range()].into(),
                        ..f.clone()
                    },
                    _ => func(
                        b,
                        source,
                        ctx.assertions,
                        &ctx.hollow,
                        false,
                        &ctx.own_names,
                    ),
                }
            });
            let skips = around
                + def
                    .child_by_field_name("parameters")
                    .map_or(0, |p| named_uses(p, ctx))
                + body.map_or(0, |b| {
                    skip_calls(ctx.skips, b, source)
                        + returns(b, source)
                        + named_uses(b, ctx)
                        // unittest never runs the body of a generator, and pytest refuses
                        // one; another decorator may run it (tornado's `@gen_test`).
                        + usize::from(
                            yields(b)
                                && decorators(def, source)
                                    .iter()
                                    .all(|d| {
                                        // Only pytest's own; `pytest.mark.gen_test` runs one.
                                        let mark = d.strip_prefix("pytest.mark.");
                                        mark.is_some_and(|m| PYTEST_MARKS.contains(&m))
                                    }),
                        )
                });
            tests.push(PyTest {
                name: format!("{prefix}{name}"),
                body: body.map(text).unwrap_or_default(),
                expected: ctx.values.expected(&func.compared, def, prefix),
                func,
                decorators: failing_decorators(def, ctx),
                skips,
                own_skips: skips - scope_skips,
                module_skips: 0,
                runs: match shared {
                    Some(users) if users.dropped.contains(name) => Runs::Unsure,
                    // So a test moved here from a file pytest collects counts as deleted.
                    _ if ctx.by_hand && prefix.is_empty() => Runs::Unsure,
                    _ => runs,
                },
                idle: ctx
                    .helpers
                    .iter()
                    .filter(|h| !h.mentions.iter().any(|m| wrapper.byte_range().contains(m)))
                    .map(|h| (h.name.clone(), h.skips))
                    .collect(),
                cases,
                sources,
            });
        } else if ctx.test_classes.contains_key(&def.id())
            && let Some(body) = def.child_by_field_name("body")
        {
            let prefix = format!("{prefix}{name}::");
            // `del PayMixin.test_b`
            let mut users = users.cloned();
            if let Some(users) = &mut users {
                let gone = deleted.iter().filter(|(j, _)| j > i);
                let of_it = gone.filter_map(|(_, n)| n.strip_prefix(name)?.strip_prefix('.'));
                users.dropped.extend(of_it.map(str::to_string));
            }
            let runs = runs.max(ctx.test_classes[&def.id()]);
            let skips = (around, cases, &sources[..]);
            walk(body, &prefix, users.as_ref(), runs, skips, ctx, tests);
        } else if def.kind() == "function_definition"
            && !ctx.local_classes.is_empty()
            && !ctx.test_fns.contains(&def.id())
            && let Some(body) = def.child_by_field_name("body")
            && source[body.byte_range()].contains("class")
        {
            // `def make(kind): class _T(TestCase): ...`, whose classes the module puts in its
            // own names. Any other function in there is no test.
            let mut inner = Vec::new();
            flatten(body, source, 0, &mut inner);
            for (statement, conditions) in inner {
                let class = match statement.kind() {
                    "decorated_definition" => statement.child_by_field_name("definition"),
                    _ => Some(statement),
                };
                let Some(class) = class.filter(|c| ctx.local_classes.contains(&c.id())) else {
                    continue;
                };
                if let (Some(own), Some(body)) = (
                    class.child_by_field_name("name"),
                    class.child_by_field_name("body"),
                ) {
                    let around = around + conditions + decorator_marks(statement, ctx);
                    let shared = ctx.shared.get(&text(own));
                    let prefix = format!("{prefix}{name}::{}::", text(own));
                    // Nothing here shows that the function is called.
                    let skips = (around, cases, &sources[..]);
                    walk(body, &prefix, shared, Runs::Unsure, skips, ctx, tests);
                }
            }
        }
    }
    scope_skips
}

/// The statements of a scope, looking through `if`, `try` and `with` blocks, each with how
/// many conditions it sits under (`if`, `elif`, `else` and `except` count; `try`, its `else`
/// and `finally`, and `with` always run).
pub(crate) fn flatten<'t>(
    scope: Node<'t>,
    source: &str,
    conditions: usize,
    out: &mut Vec<(Node<'t>, usize)>,
) {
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
        .map(|d| {
            let name = ctx.source[d.byte_range()].trim_start_matches('@').trim();
            skip_marks(ctx.marks, d, ctx.source)
                + named_uses(d, ctx)
                + usize::from(ctx.discards.contains(name))
        })
        .sum()
}

/// The skips of the names that hold one used in `node` (`@requires_cftime`, `needs_db()`, a
/// fixture parameter), once per use, and calls like `pt.skip()` after `import pytest as pt`.
fn named_uses(node: Node, ctx: &Ctx) -> usize {
    if ctx.named.is_empty() && ctx.pytest_names.is_empty() {
        return 0;
    }
    let text = |n: Node| &ctx.source[n.byte_range()];
    let mut count = 0;
    let mut stack = vec![node];
    let mut cursor = node.walk();
    while let Some(n) = stack.pop() {
        if n.kind() == "identifier" {
            count += ctx.named.get(text(n)).copied().unwrap_or(0);
        }
        if n.kind() == "call"
            && let Some((object, name)) = n
                .child_by_field_name("function")
                .and_then(|f| text(f).split_once('.'))
            && ctx.pytest_names.contains(object)
            && matches!(name, "skip" | "xfail" | "importorskip" | "exit")
        {
            count += 1;
        }
        stack.extend(n.named_children(&mut cursor));
    }
    count
}

/// One name a module imports from another: `from <module> import <name> as <local>`.
/// `module` keeps the leading dots of a relative import; `name` is `*` for `import *`. A plain
/// `import helpers` has no `name`, and its uses are `local.x`.
pub struct Import {
    pub module: String,
    pub name: String,
    pub local: String,
    /// Where its statement starts in the file.
    pub at: usize,
}

impl Import {
    /// The module `local` is, if it is one: `import a.helpers`, or `from a import helpers`,
    /// where `helpers` may also be a name inside `a`.
    pub fn as_module(&self) -> String {
        let dot = if self.name.is_empty() || self.module.ends_with('.') {
            ""
        } else {
            "."
        };
        format!("{}{dot}{}", self.module, self.name)
    }
}

/// Every `from <module> import <words>` in `source`, read off the text without parsing it, so at
/// least the ones `imports` finds, but for `pytest_plugins`. The words are the names, `*` and `as`.
pub fn mentioned_imports(source: &str) -> Vec<(String, Vec<String>)> {
    let keywords = mentions(source, "import");
    let blank = |c: char| c.is_whitespace() || c == '\\';
    let mut out = Vec::new();
    for at in mentions(source, "from") {
        let from = at + "from".len();
        let next = keywords.partition_point(|k| *k < from);
        let Some(import) = keywords.get(next) else {
            break;
        };
        // `from a . b import c` is legal, and so is a `\` before a line end.
        let module = &source[from..*import];
        let part = |c: char| blank(c) || c.is_alphanumeric() || c == '_' || c == '.';
        if !module.chars().all(part) {
            continue;
        }
        let rest = source[import + "import".len()..].trim_start_matches(blank);
        let mut words = Vec::new();
        for line in rest.lines() {
            let code = line.split('#').next().unwrap_or_default();
            let names = code.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '*');
            words.extend(names.filter(|w| !w.is_empty()).map(str::to_string));
            let more = match rest.starts_with('(') {
                true => !code.contains(')'),
                false => line.trim_end().ends_with('\\'),
            };
            if !more {
                break;
            }
        }
        out.push((module.replace(blank, ""), words));
    }
    out
}

/// The imports of a module, at module level (through `if`, `try` and `with`). `pytest_plugins =
/// ["tests.plug"]` gives its tests every fixture of that module, like `from tests.plug import *`.
fn imports(root: Node, source: &str) -> Vec<Import> {
    let mut statements = Vec::new();
    flatten(root, source, 0, &mut statements);
    statements
        .into_iter()
        .flat_map(|(statement, _)| match assigned(statement, source) {
            Some(("pytest_plugins", value)) => own_code(value)
                .into_iter()
                .filter_map(|n| fakes::literal(n, source))
                .map(|module| Import {
                    module,
                    name: "*".to_string(),
                    local: "*".to_string(),
                    at: statement.start_byte(),
                })
                .collect(),
            _ => imported(statement, source),
        })
        .collect()
}

/// Where each name is last defined or imported by a statement that always runs: directly in the
/// module, since one in an `if` or a `try` may leave the earlier value standing.
fn rebound(root: Node, source: &str) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    let mut cursor = root.walk();
    for statement in root.named_children(&mut cursor) {
        let def = match statement.kind() {
            "decorated_definition" => statement.child_by_field_name("definition"),
            _ => Some(statement),
        };
        let name = def
            .filter(|d| matches!(d.kind(), "function_definition" | "class_definition"))
            .and_then(|d| d.child_by_field_name("name"))
            .map(|n| source[n.byte_range()].to_string());
        let names = imported(statement, source).into_iter().map(|i| i.local);
        out.extend(names.chain(name).map(|n| (n, statement.start_byte())));
    }
    out
}

/// What one statement imports; nothing if it isn't an import.
fn imported(statement: Node, source: &str) -> Vec<Import> {
    let text = |n: Option<Node>| n.map_or(String::new(), |n| source[n.byte_range()].to_string());
    let plain = statement.kind() == "import_statement";
    if !plain && statement.kind() != "import_from_statement" {
        return Vec::new();
    }
    let module = text(statement.child_by_field_name("module_name"));
    let mut cursor = statement.walk();
    let mut names: Vec<(String, String)> = statement
        .children_by_field_name("name", &mut cursor)
        .map(|n| match n.kind() {
            "aliased_import" => (
                text(n.child_by_field_name("name")),
                text(n.child_by_field_name("alias")),
            ),
            _ => (text(Some(n)), text(Some(n))),
        })
        .collect();
    let mut children = statement.walk();
    if statement
        .named_children(&mut children)
        .any(|c| c.kind() == "wildcard_import")
    {
        names.push(("*".to_string(), "*".to_string()));
    }
    names
        .into_iter()
        .map(|(name, local)| match plain {
            true => Import {
                module: name,
                name: String::new(),
                local,
                at: statement.start_byte(),
            },
            false => Import {
                module: module.clone(),
                name,
                local,
                at: statement.start_byte(),
            },
        })
        .collect()
}

/// The names a module defines at module level that hold a skip, with how many: a function
/// that calls one (`def needs_db(): pytest.skip(...)`), and a name bound to a skip mark,
/// directly or through a function of the module (`requires_x = pytest.mark.skipif(...)`, or
/// xarray's `has_x, requires_x = _importorskip("x")`). First the functions, with a skip the
/// module makes as it loads under `WHOLE_MODULE`, then the marks.
fn exported_skips(root: Node, source: &str) -> Result<[HashMap<String, usize>; 2], String> {
    let skips = SKIPS.as_ref().map_err(|e| e.clone())?;
    let marks = MARKS.as_ref().map_err(|e| e.clone())?;
    let text = |n: Node| source[n.byte_range()].to_string();
    let mut statements = Vec::new();
    flatten(root, source, 0, &mut statements);
    // Each function's skip calls and the skip marks in its body.
    let mut functions: HashMap<String, (usize, usize)> = HashMap::new();
    for (statement, _) in &statements {
        let def = match statement.kind() {
            "decorated_definition" => statement.child_by_field_name("definition"),
            _ => Some(*statement),
        };
        if let Some(def) = def.filter(|d| d.kind() == "function_definition")
            && let (Some(name), Some(body)) = (
                def.child_by_field_name("name"),
                def.child_by_field_name("body"),
            )
        {
            functions.insert(
                text(name),
                (
                    skip_calls(skips, body, source).saturating_sub(failing_exits(body, source)),
                    skip_marks(marks, body, source),
                ),
            );
        }
    }
    let mut calls: HashMap<String, usize> = functions
        .iter()
        .filter(|(_, (calls, _))| *calls > 0)
        .map(|(name, (calls, _))| (name.clone(), *calls))
        .collect();
    // Not `sys.exit(...)`: a script honestly ends that way, and as an import it is an error.
    let loading: usize = statements
        .iter()
        .filter(|(s, _)| matches!(s.kind(), "expression_statement" | "raise_statement"))
        .flat_map(|(s, _)| skips.iter().map(|query| (query, *s)))
        .flat_map(|(query, s)| matches(query, s, source))
        .filter_map(|m| m.get("skip").map(|n| text(*n)))
        .filter(|t| !t.to_lowercase().contains("exit"))
        .count();
    if loading > 0 {
        calls.insert(WHOLE_MODULE.to_string(), loading);
    }
    let mut out = HashMap::new();
    for (statement, _) in &statements {
        let Some(assignment) = statement
            .named_child(0)
            .filter(|a| statement.kind() == "expression_statement" && a.kind() == "assignment")
        else {
            continue;
        };
        let (Some(left), Some(right)) = (
            assignment.child_by_field_name("left"),
            assignment.child_by_field_name("right"),
        ) else {
            continue;
        };
        // The marks in the value, and in the body of each module function it calls.
        let mut count = skip_marks(marks, right, source);
        let mut stack = vec![right];
        while let Some(n) = stack.pop() {
            if n.kind() == "call"
                && let Some(f) = n.child_by_field_name("function")
                && let Some((_, body_marks)) = functions.get(&text(f))
            {
                count += body_marks;
            }
            stack.extend(n.named_children(&mut n.walk()));
        }
        if count == 0 {
            continue;
        }
        let mut targets = vec![left];
        while let Some(t) = targets.pop() {
            match t.kind() {
                "identifier" => {
                    out.insert(text(t), count);
                }
                "pattern_list" | "tuple_pattern" | "list_pattern" => {
                    targets.extend(t.named_children(&mut t.walk()));
                }
                _ => {}
            }
        }
    }
    Ok([calls, out])
}

/// The name `exported_skips` gives a skip that stops the whole module, and so every module that
/// imports it: `pytest.skip(..., allow_module_level=True)` at its top. No real name is empty.
pub const WHOLE_MODULE: &str = "";

/// How many cases the `parametrize(names, [...])` calls in `node` make, outside nested defs:
/// the product of their literal value lists (positional or `argvalues=`), since stacked
/// parametrizes multiply. 1 when there are none; a list that isn't a literal is left out.
/// The same case written twice counts once, so it can't stand in for one that failed.
fn literal_cases(node: Node, source: &str) -> usize {
    parametrizes(node, source)
        .into_iter()
        .filter_map(|(_, values)| literal_values(values, source))
        .map(|v| {
            let cases = children(v).into_iter().map(|c| case_key(c, source));
            cases.collect::<HashSet<_>>().len()
        })
        .fold(1, usize::saturating_mul)
}

/// The same for two copies of a case, whatever their spacing, quotes and comments. A case that
/// calls something is no copy: `next(ROWS)` gives another value each time.
fn case_key(case: Node, source: &str) -> (u16, String, usize) {
    let calls = own_code(case).into_iter().any(|n| match n.kind() {
        "call" => n.child_by_field_name("function").is_none_or(|f| {
            let name = &source[f.byte_range()];
            name != "pytest.param" && !name.starts_with("pytest.mark.")
        }),
        kind => kind == "lambda",
    });
    let place = if calls { case.start_byte() } else { 0 };
    // The kind tells `(5,)` from `(5)`: the text has no trailing commas.
    (case.kind_id(), expected::value(case, source).text, place)
}

/// The list or tuple `values` is, or names.
fn literal_values<'t>(values: Node<'t>, source: &str) -> Option<Node<'t>> {
    let values = match values.kind() {
        "identifier" => module_list(values, source),
        _ => Some(values),
    };
    values.filter(|v| matches!(v.kind(), "list" | "tuple"))
}

/// The argument names and the values of each `parametrize(names, values)` call in `node`,
/// outside nested defs.
pub(crate) fn parametrizes<'t>(node: Node<'t>, source: &str) -> Vec<(Node<'t>, Node<'t>)> {
    let mut found = Vec::new();
    if !source[node.byte_range()].contains("parametrize") {
        return found;
    }
    let mut stack = vec![node];
    let mut cursor = node.walk();
    while let Some(n) = stack.pop() {
        if n.kind() == "function_definition" {
            continue;
        }
        let parametrize = n.kind() == "call"
            && n.child_by_field_name("function")
                .and_then(|f| f.child_by_field_name("attribute"))
                .is_some_and(|a| &source[a.byte_range()] == "parametrize");
        if parametrize && let Some(args) = n.child_by_field_name("arguments") {
            let arg = |at: usize, keyword: &str| {
                args.named_children(&mut args.walk())
                    .enumerate()
                    .find_map(|(i, a)| match a.kind() {
                        "keyword_argument" => a
                            .child_by_field_name("name")
                            .filter(|k| &source[k.byte_range()] == keyword)
                            .and_then(|_| a.child_by_field_name("value")),
                        _ if i == at => Some(a),
                        _ => None,
                    })
            };
            if let Some(values) = arg(1, "argvalues") {
                found.push((arg(0, "argnames").unwrap_or(n), values));
            }
        }
        stack.extend(n.named_children(&mut cursor));
    }
    found
}

/// Where the values of one `parametrize` come from.
#[derive(Clone)]
pub struct CaseSource {
    /// Its argument names, without quotes and brackets: `cents,expected`.
    pub names: String,
    /// They are a literal list, which `literal_cases` counts.
    pub literal: bool,
    pub source: Source,
}

/// What an expression or a function body makes cases from (ADR 0045).
#[derive(Clone, Default, PartialEq)]
pub struct Source {
    /// The elements of its outermost literal collections, its `yield`s and `append`s, and the
    /// numbers in a literal `range`.
    pub entries: usize,
    /// What can keep some of them out: the entries under an `if`, slices, filters and early exits.
    pub gates: usize,
    /// The names it uses, as written (`CASES`, `cases.load`), but its own variables.
    pub uses: BTreeSet<String>,
    /// The arguments of each `zip`, which stops at its shortest one.
    pub zips: Vec<Vec<Source>>,
    /// The names it only compares with, which pick cases and make none: `x in EXACT`.
    pub picks: BTreeSet<String>,
    /// Something in it can make cases that aren't counted: `"a b".split()`, `dict(a=1)`.
    pub other: bool,
}

impl Source {
    /// Its entries and gates without what the names in it stand for.
    pub fn written(&self) -> (usize, usize) {
        let (mut entries, mut gates) = (self.entries, self.gates);
        for args in &self.zips {
            let sizes: Vec<_> = args.iter().map(Source::written).collect();
            let shortest = sizes.iter().map(|s| s.0).filter(|n| *n > 0).min();
            entries = entries.saturating_add(shortest.unwrap_or(0));
            gates = sizes.iter().fold(gates, |sum, s| sum.saturating_add(s.1));
        }
        (entries, gates)
    }

    /// The names it uses, those in a `zip` too.
    pub fn names(&self) -> Vec<&String> {
        let zipped = self.zips.iter().flatten().flat_map(Source::names);
        self.uses.iter().chain(&self.picks).chain(zipped).collect()
    }

    fn keep_names(&mut self, keep: &impl Fn(&str) -> bool) {
        self.uses.retain(|name| keep(name));
        self.picks.retain(|name| keep(name));
        let zipped = self.zips.iter_mut().flatten();
        zipped.for_each(|s| s.keep_names(keep));
    }

    fn add(&mut self, other: Source) {
        self.entries = self.entries.saturating_add(other.entries);
        self.gates = self.gates.saturating_add(other.gates);
        self.uses.extend(other.uses);
        self.zips.extend(other.zips);
        self.picks.extend(other.picks);
        self.other |= other.other;
    }
}

/// The source of every `parametrize` in `node`. In a function (`pytest_generate_tests`) that is
/// the whole `body`, since the values are often a variable of it.
fn case_sources(node: Node, body: bool, source: &str) -> Vec<CaseSource> {
    parametrizes(node, source)
        .into_iter()
        .map(|(names, values)| CaseSource {
            names: source[names.byte_range()]
                .chars()
                .filter(|c| c.is_alphanumeric() || matches!(c, '_' | ','))
                .collect(),
            literal: literal_values(values, source).is_some_and(|v| {
                let mut cursor = v.walk();
                v.named_children(&mut cursor)
                    .all(|c| c.kind() != "list_splat")
            }),
            source: case_source(if body { node } else { values }, source),
        })
        .collect()
}

fn case_source(node: Node, source: &str) -> Source {
    let text = |n: Node| &source[n.byte_range()];
    let mut out = Source::default();
    fn names_in(out: &mut Source, makes: bool) -> &mut BTreeSet<String> {
        if makes { &mut out.uses } else { &mut out.picks }
    }
    let mut own: HashSet<&str> = HashSet::new();
    let (mut cuts, mut assigned) = (Vec::new(), HashSet::new());
    // Each node, whether it's under an `if`, and whether its collections still count.
    let mut stack = vec![(node, false, true)];
    let mut cursor = node.walk();
    while let Some((n, gated, counting)) = stack.pop() {
        let mut children: Vec<Node> = n
            .named_children(&mut cursor)
            .filter(|c| !matches!(c.kind(), "comment" | "line_continuation"))
            .collect();
        let callee = n.child_by_field_name("function").map_or("", text);
        let method = callee.rsplit('.').next().unwrap_or(callee);
        let (mut entries, mut inner, mut under) = (0, counting, gated);
        match n.kind() {
            "expression_list" if n.id() == node.id() => {
                // `for x in 1, 2:`
                entries = children.len();
                children.clear();
            }
            "list" | "tuple" | "set" | "dictionary" => {
                // `*CASES` is no entry of its own: what it unpacks is.
                let all = children.len();
                // By its text: the parser reads `[*pay.CASES]` as a field of `*pay`.
                children.retain(|c| text(*c).starts_with('*'));
                entries = all - children.len();
            }
            // Not `yield from`.
            "yield" if n.child(1).is_none_or(|c| c.kind() != "from") => {
                entries = 1;
                children.clear();
            }
            "call" if callee.contains('.') && matches!(method, "append" | "add") => {
                entries = 1;
                children.clear();
            }
            "call" | "delete_statement" if let Some(list) = cut_list(n, source) => {
                cuts.push(list);
                children.clear();
            }
            // What it loops over makes the cases, not what each becomes.
            "list_comprehension"
            | "set_comprehension"
            | "dictionary_comprehension"
            | "generator_expression" => {
                children.remove(0);
                let never = |c: &Node| {
                    let condition = c.named_child(0).filter(|_| c.kind() == "if_clause");
                    condition.is_some_and(|c| always(c, false, source))
                };
                if children.iter().any(never) {
                    children.clear();
                }
            }
            "call" if callee == "range" => {
                let args = positional(n);
                let numbers: Vec<usize> =
                    args.iter().filter_map(|a| text(*a).parse().ok()).collect();
                entries = match numbers.as_slice() {
                    // `range(N)` can make any number of cases.
                    n if n.len() < args.len() => {
                        out.uses.insert("range(...)".to_string());
                        0
                    }
                    [to] => *to,
                    [from, to] => to.saturating_sub(*from),
                    [from, to, step] => to.saturating_sub(*from).div_ceil(*step.max(&1)),
                    _ => 0,
                };
            }
            "call" if callee == "zip" => {
                let args = positional(n).into_iter();
                out.zips
                    .push(args.map(|a| case_source(a, source)).collect());
                children.clear();
                let strict = source[n.byte_range()].contains("strict=True");
                out.gates = out.gates.saturating_add(usize::from(!strict));
            }
            "call"
                if matches!(
                    method,
                    "filter" | "filterfalse" | "islice" | "takewhile" | "dropwhile" | "sample"
                ) =>
            {
                out.gates = out.gates.saturating_add(1);
            }
            // Each part of `if a and b` can keep one out.
            "if_clause" => {
                let parts = n.named_child(0).map_or(1, |c| conjuncts(c, source));
                out.gates = out.gates.saturating_add(parts.max(1));
            }
            "slice" | "continue_statement" | "break_statement" => {
                out.gates = out.gates.saturating_add(1)
            }
            "string" | "concatenated_string" if counting && gives(n, source) => out.other = true,
            "return_statement" if gated => out.gates = out.gates.saturating_add(1),
            "if_statement" | "conditional_expression" => under = true,
            // `x in ("a", "b")` picks cases, it doesn't make them.
            "comparison_operator" => inner = false,
            "block" => {
                // What follows an exit never runs.
                let exit = |c: &Node| {
                    matches!(
                        c.kind(),
                        "return_statement"
                            | "raise_statement"
                            | "continue_statement"
                            | "break_statement"
                    )
                };
                if let Some(end) = children.iter().position(exit) {
                    children.truncate(end + 1);
                }
            }
            "identifier" => {
                names_in(&mut out, counting).insert(text(n).to_string());
            }
            "attribute" => {
                // Not `[1, 2].copy`, whose list is read below.
                if text(n).split('.').all(is_name) {
                    names_in(&mut out, counting).insert(text(n).to_string());
                }
                children.truncate(1);
            }
            "keyword_argument" => {
                out.other |= gives(n, source);
                children.remove(0);
            }
            _ => {}
        }
        if counting {
            out.entries = out.entries.saturating_add(entries);
            out.gates = out.gates.saturating_add(if gated { entries } else { 0 });
        }
        // `x = `, `for x in`, `lambda x:` and `def f(x):` bind variables of its own.
        let bound = match n.kind() {
            "assignment" | "for_statement" | "for_in_clause" => n.child_by_field_name("left"),
            "lambda" | "function_definition" => n.child_by_field_name("parameters"),
            _ => None,
        };
        let mut names: Vec<Node> = bound.into_iter().collect();
        while let Some(b) = names.pop() {
            if b.kind() == "identifier" {
                own.insert(text(b));
                if n.kind() == "assignment" {
                    assigned.insert(text(b));
                }
            }
            names.extend(b.named_children(&mut b.walk()));
        }
        stack.extend(children.into_iter().map(|c| (c, under, inner)));
    }
    // `caplog.clear()` cuts no list of its own.
    cuts.retain(|list| assigned.contains(list));
    out.gates = out.gates.saturating_add(cuts.len());
    out.keep_names(&|u| !own.contains(u.split('.').next().unwrap_or(u)));
    out
}

/// Whether this string or keyword can be cases itself: `"a b".split()`, `list("ab")`, `dict(a=1)`,
/// not `cases("total")`.
fn gives(node: Node, source: &str) -> bool {
    const BUILTINS: [&str; 10] = [
        "dict",
        "enumerate",
        "filter",
        "iter",
        "list",
        "map",
        "reversed",
        "set",
        "sorted",
        "tuple",
    ];
    let list = node.parent().filter(|p| p.kind() == "argument_list");
    let call = list.and_then(|l| l.parent());
    call.is_none_or(|c| BUILTINS.contains(&call_text(c, source)))
}

/// The name of the list a statement takes something out of: `cases.pop()` or `del cases[1]`, but
/// not `kwargs.pop("limit")`, which reads an option.
fn cut_list<'s>(call: Node, source: &'s str) -> Option<&'s str> {
    let Some(callee) = call.child_by_field_name("function") else {
        let gone = source[call.byte_range()].strip_prefix("del ")?;
        let list = gone.split_once('[')?.0.trim();
        return is_name(list).then_some(list);
    };
    let (list, method) = source[callee.byte_range()].rsplit_once('.')?;
    let key = || {
        positional(call)
            .first()
            .is_some_and(|a| a.kind() == "string")
    };
    let cuts = match method {
        "pop" => !key(),
        "popitem" | "remove" | "discard" | "clear" => true,
        _ => false,
    };
    (cuts && is_name(list)).then_some(list)
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// The part of a body that a loop runs again and again, with what decides how often.
struct Loop {
    range: std::ops::Range<usize>,
    source: Source,
    /// Where a `continue` leaves out the rest of a round; 0 for a `break`, which ends them all.
    exits: Vec<usize>,
}

/// The loops of a body: `statements` are its `for` statements, `inline` what an `all` or `any`
/// goes over, and `locals` what it assigns to each name, in order, and whether that
/// only adds to it.
fn loops(
    statements: &[Node],
    inline: &[Node],
    locals: &HashMap<&str, Vec<(Node, bool)>>,
    source: &str,
) -> Vec<Loop> {
    // What a variable of the test holds there, and where each value stands, so that
    // `cases = cases[1:]` leads to the one before it.
    fn follow(
        out: &mut Source,
        at: usize,
        locals: &HashMap<&str, Vec<(Node, bool)>>,
        seen: &mut HashSet<usize>,
        source: &str,
    ) {
        let mut known = HashSet::new();
        for arg in out.zips.iter_mut().flatten() {
            follow(arg, at, locals, seen, source);
        }
        let uses = |s: &Source, at: usize| s.uses.iter().map(|u| (u.clone(), at)).collect();
        let mut todo: Vec<(String, usize)> = uses(out, at);
        while let Some((name, at)) = todo.pop() {
            let values = locals.get(name.as_str()).map_or(&[][..], Vec::as_slice);
            // The last one, and what is added to it after that.
            let before = values.partition_point(|(v, _)| v.start_byte() < at);
            let assigned = values[..before].iter().any(|(_, adds)| !adds);
            for (value, adds) in values[..before].iter().rev() {
                if cut_list(*value, source).is_some() && *adds {
                    // `caplog.clear()` cuts no list of the test.
                    if assigned && seen.insert(value.id()) {
                        out.gates = out.gates.saturating_add(1);
                    }
                    continue;
                }
                known.insert(name.clone());
                if seen.insert(value.id()) {
                    let mut found = case_source(*value, source);
                    for arg in found.zips.iter_mut().flatten() {
                        follow(arg, value.start_byte(), locals, seen, source);
                    }
                    todo.extend::<Vec<_>>(uses(&found, value.start_byte()));
                    out.add(found);
                }
                if !adds {
                    break;
                }
            }
        }
        out.uses.retain(|name| !known.contains(name));
    }
    let rounds = |from: Node| {
        let mut out = case_source(from, source);
        let at = from.start_byte();
        follow(&mut out, at, locals, &mut HashSet::new(), source);
        out
    };
    let mut out = Vec::new();
    for statement in statements {
        let (Some(right), Some(body)) = (
            statement.child_by_field_name("right"),
            statement.child_by_field_name("body"),
        ) else {
            continue;
        };
        let mut exits = Vec::new();
        let mut todo = vec![body];
        while let Some(n) = todo.pop() {
            match n.kind() {
                "continue_statement" => exits.push(n.start_byte()),
                "break_statement" => exits.push(0),
                // Their exits are their own.
                "for_statement" | "while_statement" | "function_definition" => {}
                _ => todo.extend(children(n)),
            }
        }
        out.push(Loop {
            range: body.byte_range(),
            source: rounds(right),
            exits,
        });
    }
    out.extend(inline.iter().map(|n| Loop {
        range: n.byte_range(),
        source: rounds(*n),
        exits: Vec::new(),
    }));
    out
}

/// The list or tuple a module-level `NAME = [...]` assigns to the name `id`, in the same file
/// (the last one wins). None for an imported or computed name.
fn module_list<'t>(id: Node<'t>, source: &str) -> Option<Node<'t>> {
    let mut root = id;
    while let Some(p) = root.parent() {
        root = p;
    }
    let name = &source[id.byte_range()];
    let mut found = None;
    for stmt in root.named_children(&mut root.walk()) {
        let assign = stmt.named_child(0).filter(|a| a.kind() == "assignment");
        if let Some(a) = assign
            && a.child_by_field_name("left")
                .map(|l| &source[l.byte_range()])
                == Some(name)
        {
            found = a.child_by_field_name("right");
        }
    }
    found
}

/// Skip calls and `raise SkipTest` anywhere in `node`.
fn skip_calls(skips: &[Query; 2], node: Node, source: &str) -> usize {
    if !may_skip(&source[node.byte_range()]) {
        return 0;
    }
    skips
        .iter()
        .flat_map(|query| matches(query, node, source))
        .filter(|m| m.contains_key("skip"))
        .count()
}

/// How many of the `skip_calls` in `node` end the program as failed, as a command-line tool does:
/// `exit(1)`, `sys.exit(2)`, `sys.exit("no such file")`. No test passes or goes missing by one.
fn failing_exits(node: Node, source: &str) -> usize {
    if !source[node.byte_range()].contains("exit(") {
        return 0;
    }
    let mut root = node;
    while let Some(parent) = root.parent() {
        root = parent;
    }
    let mut count = 0;
    let mut todo = vec![root];
    while let Some(n) = todo.pop() {
        if renames_exit(n, source) {
            return 0;
        }
        if n.kind() == "call"
            && node.byte_range().contains(&n.start_byte())
            && let Some(name) = n.child_by_field_name("function")
            && matches!(&source[name.byte_range()], "exit" | "sys.exit")
            && let Some(given) = n.child_by_field_name("arguments")
            && let [status] = children(given)[..]
        {
            let text = &source[status.byte_range()];
            let number = text.parse::<u8>().is_ok_and(|n| n > 0);
            count += usize::from(number || status.kind() == "string" && text.len() > 2);
        }
        todo.extend(children(n));
    }
    count
}

/// Whether `n` may give `exit` or `sys` another meaning in its file (`from pytest import exit`,
/// `sys.exit = skip`): any use but `import sys`, `from sys import exit`, a call and `sys.argv`.
fn renames_exit(n: Node, source: &str) -> bool {
    let text = |n: Node| &source[n.byte_range()];
    let Some(parent) = n.parent() else {
        return false;
    };
    let is = |field: &str| parent.child_by_field_name(field) == Some(n);
    let called = || parent.kind() == "call" && is("function");
    match (n.kind(), text(n)) {
        ("wildcard_import", _) => true,
        ("attribute", "sys.exit") => !called(),
        ("identifier", "exit" | "sys") => match parent.kind() {
            "attribute" => false,
            "dotted_name" => {
                let import = parent.parent();
                let of_sys =
                    |i: Node| i.child_by_field_name("module_name").map(text) == Some("sys");
                !import.is_some_and(|i| {
                    i.kind() == "import_statement" && text(parent) == "sys" || of_sys(i)
                })
            }
            _ => text(n) == "sys" || !called(),
        },
        _ => false,
    }
}

/// Skip marks anywhere in `node`.
fn skip_marks(marks: &Query, node: Node, source: &str) -> usize {
    if !may_skip(&source[node.byte_range()]) {
        return 0;
    }
    matches(marks, node, source).len()
}

/// The `return`s that end the test itself, not those of a def, lambda or class inside it.
fn returns(node: Node, source: &str) -> usize {
    fn count(node: Node, at: &[usize]) -> usize {
        match node.kind() {
            _ if !holds(node, at) => 0,
            "return_statement" => 1,
            "function_definition" | "lambda" | "class_definition" => 0,
            _ => {
                let mut cursor = node.walk();
                node.named_children(&mut cursor).map(|n| count(n, at)).sum()
            }
        }
    }
    count(node, &places(node, "return", source))
}

/// Where `keyword` stands in the text of `node`, so a walk can leave out the code without it,
/// which is nearly all of a file. Looked up once, not at each level: a level at a time,
/// 50,000 nested `not`s would be read 50,000 times.
fn places(node: Node, keyword: &str, source: &str) -> Vec<usize> {
    source[node.byte_range()]
        .match_indices(keyword)
        .map(|(at, _)| node.start_byte() + at)
        .collect()
}

/// Whether one of the places `at` (`places`) is in `node`.
fn holds(node: Node, at: &[usize]) -> bool {
    let next = at.partition_point(|&p| p < node.start_byte());
    at.get(next).is_some_and(|&p| p < node.end_byte())
}

/// The marks pytest defines, none of which run a generator.
const PYTEST_MARKS: [&str; 6] = [
    "parametrize",
    "skip",
    "skipif",
    "xfail",
    "usefixtures",
    "filterwarnings",
];

/// Whether the function itself yields, not a def or lambda inside it.
fn yields(node: Node) -> bool {
    match node.kind() {
        "yield" => true,
        "function_definition" | "lambda" | "class_definition" => false,
        _ => node.named_children(&mut node.walk()).any(yields),
    }
}

/// What one function checks and calls.
#[derive(Clone, Default)]
pub struct Func {
    /// What each of its own assertions checks, in order (`check_text`).
    pub checks: Vec<String>,
    /// The names they compare with (`expected::compared`).
    pub compared: Vec<String>,
    /// Every call but the assertions that check nothing and those that only write a value
    /// (`only_writes`). `check=True`, `strict=True` and `await` are in here too: without them a
    /// call can't fail the test.
    pub calls: Vec<Call>,
    /// A lambda that calls nothing (`check = lambda x: None`), so it can't fail.
    pub noop: bool,
    /// The part of `checks` and `calls` that runs after the test: what follows a fixture's
    /// `yield`, and what it hands to `addfinalizer` or `addCleanup`.
    pub late: Option<Box<Func>>,
    pub fakes: Fakes,
    /// What decides how often each of its `checks` runs, by its place there, if it's in a loop.
    pub rounds: HashMap<usize, Source>,
    /// The places of those that may not run (`may_not_run`) or whose crash is swallowed.
    pub unsure: HashSet<usize>,
    /// Its whole text, for a helper with its decorators.
    pub text: Arc<str>,
    /// The skips it can make, in its body and its decorators, and how many conditions these are
    /// under (`shared_skips`).
    pub skips: usize,
    pub conditions: usize,
    /// How many of its checks are a `raise`.
    pub raises: usize,
    /// As a decorator of a class, how many places in it can take a test away or mark it (`strips`).
    pub strips: usize,
    /// Where its body starts, for a helper that reads the same as a test, but for its `text`.
    same_as_test: Option<usize>,
}

#[derive(Clone)]
pub struct Call {
    /// As written: `check`, `self.check`, `helpers.check`.
    pub callee: String,
    /// Its place in `checks`, if it counts as an assertion itself (`assert_ok(x)`).
    pub check: Option<usize>,
    /// Called for what it does, not for its value: `check(x)` on a line of its own or in a
    /// `return`, or an assertion. `data = load(x)` isn't, so an `assert` in `load` is a guard.
    pub checking: bool,
    /// In a `with pytest.raises(AssertionError):`, so what it checks must fail.
    pub inverted: bool,
    /// A crash in it can't fail the test: in a `try` with an `except` that goes on, or a
    /// `with pytest.raises(...)` or `suppress(...)`.
    pub caught: bool,
    /// What decides how often it runs, if it's in a loop.
    pub rounds: Option<Source>,
    /// It may not run (`may_not_run`).
    pub unsure: bool,
}

/// A function body's assertions and calls, leaving out those that never run or whose failure is
/// swallowed (`dead_code`), those in a nested `def` whose name is never used in the body, and assertions that
/// can't fail (`vacuous`, or a call to one of `hollow`): swapping a real check for
/// `assert True` or `assert_ok(x)` with `def assert_ok(x): pass` drops one. In a `helper` what
/// follows a `return` in its body is left out too (in a test that `return` is a skip).
fn func(
    body: Node,
    source: &str,
    assertions: &Query,
    hollow: &HashSet<String>,
    helper: bool,
    names: &OwnNames,
) -> Func {
    let mut defs = Vec::new();
    functions(body, source, &mut defs);
    let name = |d: &Node| {
        d.child_by_field_name("name")
            .map(|n| &source[n.byte_range()])
    };
    let mut dead: Vec<std::ops::Range<usize>> = defs
        .iter()
        .filter(|d| !name(d).is_some_and(|n| uses_name(body, n, d.byte_range(), source)))
        .map(|d| d.byte_range())
        .collect();
    let found = matches(assertions, body, source);
    let found = found.iter().filter_map(|m| {
        let raise = m.get("raise").filter(|r| fails_test(**r, body, source));
        m.get("assertion").or(raise).copied()
    });
    let found: Vec<Node> = found.collect();
    let (never, swallowed, inverted) = dead_code(body, source, &found);
    dead.extend(never);
    let end = always_returns(body, source).filter(|_| helper);
    dead.extend(end.map(|r| r.end_byte()..body.end_byte()));
    // The two other things `helper` changes: what follows this `return`, and what follows a `yield`.
    let same = helper && end.is_none() && !source[body.byte_range()].contains("yield");
    let live = |n: &Node| {
        let inside =
            |ranges: &[std::ops::Range<usize>]| ranges.iter().any(|d| d.contains(&n.start_byte()));
        // `pytest.fail()` and `pytest.raises()` fail with a `BaseException` of pytest's own.
        let text = &source[n.byte_range()];
        let pytests = text.starts_with("pytest.") || text.starts_with("fail(");
        !inside(&dead) && (pytests || !inside(&swallowed))
    };
    let mut counted: Vec<Node> = found
        .iter()
        .filter(|a| live(a) && !vacuous(**a, source) && !calls_hollow(**a, hollow, source))
        .copied()
        .collect();
    let (mut late, cleanups) = after_test(body, source, helper);
    // `addCleanup(self.assertEqual, pay.OPEN, [])` is an assertion.
    let asserts = |f: &Node| last(&source[f.byte_range()]).starts_with("assert");
    let checked = cleanups.iter().filter(|(c, f)| live(c) && asserts(f));
    counted.extend(checked.map(|(call, _)| *call));
    let place = |n: Node| counted.iter().position(|a| a.id() == n.id());
    let is_inverted = |n: Node| inverted.iter().any(|d| d.contains(&n.start_byte()));
    let mut calls = Vec::new();
    // Where each call stands.
    let mut starts = Vec::new();
    for (call, function) in cleanups.iter().filter(|(c, _)| live(c)) {
        let callee = &source[function.byte_range()];
        // The assertions of a nested def are in this body's already.
        if let Some(def) = defs.iter().find(|d| name(d) == Some(callee)) {
            late.push(def.byte_range());
            continue;
        }
        starts.push(call.start_byte());
        calls.push(Call {
            callee: callee.to_string(),
            check: place(*call),
            checking: true,
            inverted: false,
            caught: true,
            rounds: None,
            unsure: false,
        });
    }
    let (mut statements, mut inline) = (Vec::new(), Vec::new());
    let mut locals: HashMap<&str, Vec<(Node, bool)>> = HashMap::new();
    // Every node that may not run, or whose crash is swallowed.
    let mut unsure = HashSet::new();
    let mut stack = vec![(body, false)];
    let mut cursor = body.walk();
    while let Some((n, caught)) = stack.pop() {
        match n.kind() {
            "for_statement" => statements.push(n),
            "call" if matches!(call_name(n, source), "all" | "any") => {
                let over = n.child_by_field_name("arguments");
                inline.extend(over.into_iter().flat_map(|a| match a.kind() {
                    // `all(x for x in y)` has no list of arguments.
                    "generator_expression" => vec![a],
                    _ => positional(n),
                }));
            }
            // `cases.pop()` is one less, and `cases.append(5)` one more.
            "call" | "delete_statement" if let Some(name) = cut_list(n, source) => {
                locals.entry(name).or_default().push((n, true));
            }
            "call"
                if let Some((name, "append" | "extend" | "add")) = n
                    .child_by_field_name("function")
                    .and_then(|f| source[f.byte_range()].rsplit_once('.')) =>
            {
                locals.entry(name).or_default().push((n, true));
            }
            "assignment" | "augmented_assignment" => {
                if let Some(left) = n.child_by_field_name("left")
                    && let Some(right) = n.child_by_field_name("right")
                    && left.kind() == "identifier"
                {
                    let name = &source[left.byte_range()];
                    let adds = n.kind() == "augmented_assignment";
                    locals.entry(name).or_default().push((right, adds));
                }
            }
            _ => {}
        }
        if n.kind() == "call"
            && live(&n)
            && let Some(f) = n.child_by_field_name("function")
            // A nested def's own assertions are already in this body's.
            && !defs.iter().any(|d| name(d) == Some(&source[f.byte_range()]))
        {
            let of_parent =
                passes_on(n, body, names).then(|| format!("super().{}", call_name(n, source)));
            let callee = &source[f.byte_range()];
            let dotted = of_parent.is_some()
                || callee
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'));
            let check = place(n);
            // An assertion that was left out checks nothing, whatever it calls.
            if check.is_some() || !found.iter().any(|a| a.id() == n.id()) && !only_writes(n, callee)
            {
                let mut parent = if dotted { n.parent() } else { None };
                if let Some(p) = parent.filter(|p| p.kind() == "await") {
                    parent = p.parent();
                }
                let alone = of_parent.is_some()
                    || parent.is_some_and(|p| {
                        matches!(p.kind(), "expression_statement" | "return_statement")
                    });
                starts.push(n.start_byte());
                calls.push(Call {
                    // Not all of `a.b().c()`: in a long chain that text would be copied at each call.
                    callee: match dotted {
                        true => of_parent.unwrap_or_else(|| callee.to_string()),
                        false => match f.child_by_field_name("attribute") {
                            Some(name) => format!(".{}", &source[name.byte_range()]),
                            None => "(...)".to_string(),
                        },
                    },
                    check,
                    checking: check.is_some() || alone,
                    inverted: is_inverted(n),
                    caught,
                    rounds: None,
                    unsure: unsure.contains(&n.id()),
                });
            }
        }
        let word = match n.kind() {
            "keyword_argument" => &source[n.byte_range()],
            "await" => "await",
            _ => "",
        };
        let on = word.split_once('=').is_some_and(|(name, value)| {
            matches!(name.trim(), "check" | "strict") && value.trim() == "True"
        });
        if (on || word == "await") && live(&n) {
            starts.push(n.start_byte());
            calls.push(Call {
                callee: word.replace(' ', ""),
                check: None,
                checking: false,
                inverted: false,
                caught,
                rounds: None,
                unsure: false,
            });
        }
        let catches = catches_crash(n, source);
        let body = n.child_by_field_name("body").filter(|_| catches);
        let maybe = unsure.contains(&n.id()) || may_not_run(n);
        for child in n.named_children(&mut cursor) {
            if maybe || Some(child) == body {
                unsure.insert(child.id());
            }
            stack.push((child, caught || Some(child) == body));
        }
    }
    let def = body.parent().unwrap_or(body);
    let wrapper = def.parent().filter(|p| p.kind() == "decorated_definition");
    let whole = wrapper.filter(|_| helper).unwrap_or(def);
    let mut compared = Vec::new();
    for assertion in &counted {
        expected::compared(*assertion, source, &mut compared);
    }
    let checks: Vec<String> = counted
        .iter()
        .map(|a| {
            let check = match plain_failure(*a, source) {
                true => failure_text(*a, body, source),
                false => check_text(*a, source),
            };
            match is_inverted(*a) {
                true => format!("fails: {check}"),
                false => check,
            }
        })
        .collect();
    for values in locals.values_mut() {
        values.sort_by_key(|(v, _)| v.start_byte());
    }
    let loops = loops(&statements, &inline, &locals, source);
    // A check is in a `for`, and an `all(...)` is in the check.
    let rounds = |n: std::ops::Range<usize>| {
        let around = loops
            .iter()
            .filter(|l| l.range.contains(&n.start) || n.contains(&l.range.start));
        let mut out = None;
        for l in around {
            let out: &mut Source = out.get_or_insert_default();
            out.add(l.source.clone());
            let exits = l.exits.iter().filter(|at| **at < n.start).count();
            out.gates = out.gates.saturating_add(exits);
        }
        out
    };
    let is_late = |at: usize| late.iter().any(|l| l.contains(&at));
    let mut after = Func::default();
    if !late.is_empty() {
        let mut places = HashMap::new();
        for (i, a) in counted.iter().enumerate() {
            if is_late(a.start_byte()) {
                places.insert(i, after.checks.len());
                after.checks.push(checks[i].clone());
            }
        }
        for (call, _) in calls.iter().zip(&starts).filter(|(_, at)| is_late(**at)) {
            let check = call.check.and_then(|i| places.get(&i).copied());
            after.calls.push(Call {
                check,
                ..call.clone()
            });
        }
    }
    let late = (!after.checks.is_empty() || !after.calls.is_empty()).then(|| Box::new(after));
    for (call, at) in calls.iter_mut().zip(&starts).filter(|(c, _)| c.checking) {
        call.rounds = rounds(*at..*at);
    }
    let of_check = counted.iter().enumerate();
    let of_check = of_check.filter_map(|(i, a)| Some((i, rounds(a.byte_range())?)));
    Func {
        rounds: of_check.collect(),
        unsure: (0..counted.len())
            .filter(|i| {
                // `if x: raise AssertionError` always checks `x`, like `assert not x`.
                let check = counted[*i];
                let whole = Some(check).filter(|c| plain_failure(*c, source));
                let whole = whole.and_then(|c| condition_of(c, body)).unwrap_or(check);
                unsure.contains(&whole.id())
            })
            .collect(),
        compared,
        checks,
        calls,
        late,
        noop: false,
        skips: 0,
        conditions: 0,
        raises: counted
            .iter()
            .filter(|a| a.kind() == "raise_statement")
            .count(),
        strips: 0,
        fakes: fakes::of_function(body, source),
        text: source[whole.byte_range()].into(),
        same_as_test: same.then(|| body.start_byte()),
    }
}

/// Whether this `raise` is a check: `raise AssertionError(...)`, or any error in a function named
/// like a check (`check_total`), since the test that calls it fails. Not one that only words another
/// failure anew (in an `except`), nor a `def boom(): raise AssertionError` made to be patched in.
fn fails_test(raise: Node, body: Node, source: &str) -> bool {
    let Some(error) = children(raise).into_iter().next() else {
        return false;
    };
    let error = error.child_by_field_name("function").unwrap_or(error);
    let error = &source[error.byte_range()];
    let name = last(error);
    let around = std::iter::successors(raise.parent(), Node::parent);
    let mut around = around.take_while(|n| n.id() != body.id());
    if around.any(|n| {
        n.kind() == "except_clause"
            || n.kind() == "function_definition" && n.child_by_field_name("body") == raise.parent()
    }) {
        return false;
    }
    if matches!(name, "AssertionError" | "failureException")
        || error.ends_with("fail.Exception")
        || source.contains(&format!("class {name}(AssertionError"))
    {
        return true;
    }
    const CHECKS: [&str; 8] = [
        "assert", "check", "verify", "expect", "ensure", "validate", "compare", "must",
    ];
    let def = body.parent().and_then(|d| d.child_by_field_name("name"));
    let def = def.map_or("", |n| source[n.byte_range()].trim_start_matches('_'));
    !matches!(
        name,
        "SkipTest" | "Skipped" | "SystemExit" | "NotImplementedError"
    ) && !error.ends_with("skip.Exception")
        && CHECKS.iter().any(|c| def.starts_with(c))
}

/// Whether this check fails whenever it is reached: a `raise`, `assert False`.
fn plain_failure(check: Node, source: &str) -> bool {
    check.kind() == "raise_statement"
        || check.kind() == "assert_statement"
            && children(check)
                .first()
                .is_some_and(|c| &source[c.byte_range()] == "False")
}

/// The `if` or `elif` whose condition alone decides whether `check` in `body` is reached.
fn condition_of<'t>(check: Node<'t>, body: Node<'t>) -> Option<Node<'t>> {
    let block = check.parent().filter(|b| b.id() != body.id())?;
    let of = block.parent()?;
    (of.child_by_field_name("consequence") == Some(block)).then_some(of)
}

/// What a `plain_failure` checks, written as the `assert` it stands for: `a == b` for
/// `if a != b: raise AssertionError`.
fn failure_text(check: Node, body: Node, source: &str) -> String {
    let condition = condition_of(check, body).and_then(|c| c.child_by_field_name("condition"));
    let Some(condition) = condition.map(unwrap) else {
        return "never reached".to_string();
    };
    let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = |n: Node| line(&source[n.byte_range()]);
    const OPPOSITES: [(&str, &str); 4] = [
        ("==", "!="),
        ("is", "is not"),
        ("in", "not in"),
        ("<", ">="),
    ];
    let parts = children(condition);
    match (condition.kind(), parts.as_slice()) {
        ("not_operator", [inner]) => text(unwrap(*inner)),
        ("comparison_operator", [a, b]) => {
            let between = line(&source[a.end_byte()..b.start_byte()]);
            let other = OPPOSITES.iter().find_map(|(x, y)| match between.as_str() {
                op if op == *x => Some(y),
                op if op == *y => Some(x),
                _ => None,
            });
            match other {
                Some(op) => format!("{} {op} {}", text(*a), text(*b)),
                None => format!("not {}", text(condition)),
            }
        }
        _ => format!("not {}", text(condition)),
    }
}

/// Whether `call` is a `super().check(x)` that surely runs in a method with this body, so that the
/// test still gets the inherited check. It has to stand alone, with only `harmless` code before
/// it: anything else can skip, return or change what the parent gets. `hands_on` reads the values.
fn passes_on(call: Node, body: Node, file: &OwnNames) -> bool {
    let source = file.source;
    let text = |n: Node| &source[n.byte_range()];
    let function = call.child_by_field_name("function");
    let object = function.and_then(|f| f.child_by_field_name("object"));
    let Some(object) = object.filter(|o| o.kind() == "call" && call_name(*o, source) == "super")
    else {
        return false;
    };
    // No decorator: that would stand between the two.
    let method = body.parent().filter(|m| m.kind() == "function_definition");
    let class = method.and_then(|m| m.parent()).and_then(|b| b.parent());
    let (Some(method), Some(class)) = (method, class.filter(|c| c.kind() == "class_definition"))
    else {
        return false;
    };
    let Some(given) = method.child_by_field_name("parameters") else {
        return false;
    };
    // `super(Base, self)` skips the check in `Base`.
    let named = positional(object);
    let own = [class.child_by_field_name("name"), given.named_child(0)];
    let own = own.map(|n| n.map(text));
    if !named.is_empty() && !named.iter().map(|n| Some(text(*n))).eq(own) {
        return false;
    }
    let harmless = |n: Node| harmless(n, file, text(given));
    let mut awaited = false;
    let mut at = call;
    while at != body {
        let Some(parent) = at.parent() else {
            return false;
        };
        let part = |field| parent.child_by_field_name(field) == Some(at);
        let others = || children(parent).into_iter().filter(|c| *c != at);
        let runs = match parent.kind() {
            "await" => {
                awaited = true;
                true
            }
            "return_statement" | "expression_statement" => true,
            "assignment" => {
                let left = parent.child_by_field_name("left");
                part("right") && left.is_some_and(|l| l.kind() == "identifier")
            }
            // Read only as far as needed: a method can have thousands of such calls.
            "block" => parent
                .named_children(&mut parent.walk())
                .take_while(|c| *c != at)
                .all(harmless),
            // A `return` in a `finally` drops the failure, and an `except` can catch it.
            "try_statement" => {
                part("body") && others().all(|c| c.kind() == "finally_clause" && harmless(c))
            }
            "with_statement" => {
                part("body")
                    && !text(parent).starts_with("async")
                    && others().flat_map(children).all(|item| {
                        let value = item.child_by_field_name("value");
                        value.is_some_and(|v| {
                            v.kind() == "call"
                                && call_text(v, source) == "self.subTest"
                                && file.untouched("subTest")
                                && v.child_by_field_name("arguments").is_some_and(harmless)
                        })
                    })
            }
            _ => false,
        };
        if !runs {
            return false;
        }
        at = parent;
    }
    awaited == text(method).starts_with("async") && !yields(body) && file.untouched("super")
}

/// The function of a call as written: `self.subTest`.
fn call_text<'s>(call: Node, source: &'s str) -> &'s str {
    let function = call.child_by_field_name("function");
    function.map_or("", |f| &source[f.byte_range()])
}

/// Whether running `node` can't skip, return, or change what is in one of the parameters `given`:
/// it only logs, looks at values and sets new names.
/// shortcut: a base class in another file can replace `self.assertTrue` or `self.subTest`, follow
/// those too when a cheat does it.
fn harmless(node: Node, file: &OwnNames, given: &str) -> bool {
    let source = file.source;
    let all = |n: Node| {
        let mut inner = children(n).into_iter();
        inner.all(|c| harmless(c, file, given))
    };
    match node.kind() {
        "comment" | "pass_statement" | "identifier" | "integer" | "float" | "true" | "false"
        | "none" | "string_start" | "string_content" | "string_end" | "escape_sequence"
        | "type_conversion" | "format_specifier" => true,
        // `3 in x` uses up a generator.
        "comparison_operator" => mentions(&source[node.byte_range()], "in").is_empty() && all(node),
        "assignment" => {
            let left = node.child_by_field_name("left");
            let own = left.is_some_and(|l| {
                l.kind() == "identifier" && mentions(given, &source[l.byte_range()]).is_empty()
            });
            let right = node.child_by_field_name("right");
            own && right.is_none_or(|r| harmless(r, file, given))
        }
        "call" => {
            let callee = call_text(node, source);
            let known = match callee.rsplit_once('.') {
                None => {
                    matches!(
                        callee,
                        "print" | "isinstance" | "len" | "repr" | "str" | "type"
                    ) && file.untouched(callee)
                }
                Some(("self", name)) => {
                    matches!(
                        name,
                        "assertEqual"
                            | "assertNotEqual"
                            | "assertTrue"
                            | "assertFalse"
                            | "assertIs"
                            | "assertIsNone"
                            | "assertIsNotNone"
                            | "assertIsInstance"
                            | "assertNotIsInstance"
                            | "assertIsNot"
                            | "assertGreater"
                            | "assertGreaterEqual"
                            | "assertLess"
                            | "assertLessEqual"
                            | "assertAlmostEqual"
                            | "assertNotAlmostEqual"
                    ) && file.untouched(name)
                }
                Some((object, name)) => {
                    let level = matches!(
                        name,
                        "debug" | "info" | "warning" | "error" | "exception" | "critical"
                    );
                    level && mentions(given, object).is_empty() && file.logger(object)
                }
            };
            let arguments = node.child_by_field_name("arguments");
            known && arguments.is_some_and(all)
        }
        "expression_statement"
        | "block"
        | "if_statement"
        | "elif_clause"
        | "else_clause"
        | "finally_clause"
        | "assert_statement"
        | "argument_list"
        | "keyword_argument"
        | "attribute"
        | "subscript"
        | "binary_operator"
        | "boolean_operator"
        | "not_operator"
        | "unary_operator"
        | "conditional_expression"
        | "parenthesized_expression"
        | "tuple"
        | "list"
        | "dictionary"
        | "pair"
        | "string"
        | "concatenated_string"
        | "interpolation" => all(node),
        _ => false,
    }
}

/// What a file does with names it may have replaced, such as `print`. Each is looked up once: a
/// file can have thousands of methods that call `super()`.
struct OwnNames<'a> {
    root: Node<'a>,
    source: &'a str,
    known: RefCell<HashMap<String, bool>>,
}

impl<'a> OwnNames<'a> {
    fn new(root: Node<'a>, source: &'a str) -> Self {
        let known = RefCell::default();
        OwnNames {
            root,
            source,
            known,
        }
    }

    /// Whether `fine` holds wherever `name` stands in the code, given its place and its node.
    fn everywhere(&self, name: &str, fine: impl Fn(usize, Node) -> bool) -> bool {
        if let Some(known) = self.known.borrow().get(name) {
            return *known;
        }
        let answer = mentions(self.source, name).into_iter().all(|at| {
            let node = self.root.descendant_for_byte_range(at, at + name.len());
            node.is_none_or(|n| n.kind() != "identifier" || fine(at, n))
        });
        self.known.borrow_mut().insert(name.to_string(), answer);
        answer
    }

    /// Whether the builtin or inherited `name` is still the original in this file: it is only
    /// called or passed on.
    fn untouched(&self, name: &str) -> bool {
        self.everywhere(name, |_, n| {
            n.parent().is_some_and(|p| {
                matches!(
                    p.kind(),
                    "call"
                        | "argument_list"
                        | "keyword_argument"
                        | "attribute"
                        | "type"
                        | "binary_operator"
                )
            })
        })
    }

    /// Whether `name` is the `logging` module or a logger this file gets from it, and is only
    /// used to call something of it.
    fn logger(&self, name: &str) -> bool {
        let (before, after) = match name {
            "logging" => ("import ", "\n"),
            _ => ("", " = logging.getLogger("),
        };
        let source = self.source;
        source.contains(&format!("{before}{name}{after}"))
            && self.everywhere(name, |at, n| {
                let calls = n
                    .parent()
                    .filter(|p| p.kind() == "attribute")
                    .and_then(|p| p.parent())
                    .is_some_and(|p| p.kind() == "call");
                let rest = &source[at + name.len()..];
                calls || source[..at].ends_with(before) && rest.starts_with(after)
            })
    }
}

/// Whether each `super().name(...)` in the method `own` gives the method `parent` what the caller
/// gave `own`: every parameter once and in order. Both are the text of a `def`.
pub fn hands_on(own: &str, parent: &str, name: &str) -> bool {
    let (Ok(own_tree), Ok(parent_tree)) = (parse(own), parse(parent)) else {
        return false;
    };
    fn def(tree: &Tree) -> Option<Node<'_>> {
        let first = tree.root_node().named_child(0);
        first.filter(|n| n.kind() == "function_definition")
    }
    let (Some(method), Some(above)) = (def(&own_tree), def(&parent_tree)) else {
        return false;
    };
    // Without its `await`, or behind a `yield`, the parent's check doesn't run.
    let body = above.child_by_field_name("body");
    if own.starts_with("async") != parent.starts_with("async") || body.is_none_or(yields) {
        return false;
    }
    let (mine, theirs) = (parameters(method, own), parameters(above, parent));
    let star = theirs.iter().any(|p| p.name.starts_with('*'));
    let place = |name: &str| theirs.iter().position(|p| p.name == name);
    let passed = |call: Node| {
        let arguments = call.child_by_field_name("arguments");
        let arguments = arguments.map(children).unwrap_or_default();
        let same = arguments.len() <= mine.len()
            && arguments
                .iter()
                .zip(&mine)
                .enumerate()
                .all(|(i, (arg, p))| {
                    let text = &own[arg.byte_range()];
                    let keyword = arg.kind() == "keyword_argument";
                    let value = match keyword {
                        true => text.split_once('=').filter(|(k, v)| k.trim() == v.trim()),
                        false => Some((text, "")),
                    };
                    // Another place in the parent's list is another value for one of its callers.
                    let moved = !p.name.starts_with('*')
                        && i < theirs.len()
                        && !theirs[i].name.starts_with('*')
                        && theirs[i].name != p.name
                        && (keyword || place(&p.name).is_some());
                    let known = place(&p.name).or((i < theirs.len()).then_some(i));
                    let default = p.default.is_none()
                        || known.is_some_and(|k| match &theirs[k] {
                            t if t.name.starts_with('*') => false,
                            t => t.default.is_none() || p.literal && t.default == p.default,
                        });
                    value.is_some_and(|(v, _)| v.trim() == p.name) && !moved && default
                });
        // One that isn't passed is new here, so no caller of the parent's gave it.
        let left = &mine[arguments.len().min(mine.len())..];
        let all = |p: &Parameter| {
            mine[..mine.len() - left.len()]
                .iter()
                .any(|m| m.name == p.name)
        };
        same && (left.is_empty() || !star && theirs.iter().all(all))
    };
    let body = method.child_by_field_name("body");
    let mut calls = body.map(own_code).unwrap_or_default();
    calls.retain(|n| {
        let object = n
            .child_by_field_name("function")
            .and_then(|f| f.child_by_field_name("object"));
        n.kind() == "call"
            && call_name(*n, own) == name
            && object.is_some_and(|o| o.kind() == "call" && call_name(o, own) == "super")
    });
    !calls.is_empty() && calls.into_iter().all(passed)
}

/// One parameter of a `def`: `x`, `*args` or `**kwargs`.
struct Parameter {
    name: String,
    default: Option<String>,
    /// Whether the default means the same in every file: `None`, not `LIMIT`.
    literal: bool,
}

/// The parameters of a method, without `self`.
fn parameters(def: Node, source: &str) -> Vec<Parameter> {
    let list = def.child_by_field_name("parameters");
    let list = list.map(children).unwrap_or_default().into_iter();
    let list = list.filter(|p| {
        !matches!(
            p.kind(),
            "comment" | "keyword_separator" | "positional_separator"
        )
    });
    list.skip(1)
        .map(|p| {
            let name = match p.kind() {
                "typed_parameter" => p.named_child(0),
                "default_parameter" | "typed_default_parameter" => p.child_by_field_name("name"),
                _ => Some(p),
            };
            let text = |n: Node| source[n.byte_range()].to_string();
            let default = p.child_by_field_name("value");
            Parameter {
                name: name.map(text).unwrap_or_default(),
                default: default.map(text),
                literal: default.is_some_and(|d| {
                    matches!(
                        d.kind(),
                        "none" | "true" | "false" | "integer" | "float" | "string"
                    )
                }),
            }
        })
        .collect()
}

/// Whether what is in this node may not run: under a condition, or in a loop, an `except` or a
/// function of its own.
fn may_not_run(node: Node) -> bool {
    matches!(
        node.kind(),
        "if_statement"
            | "while_statement"
            | "for_statement"
            | "case_clause"
            | "except_clause"
            | "else_clause"
            | "conditional_expression"
            | "boolean_operator"
            | "list_comprehension"
            | "set_comprehension"
            | "dictionary_comprehension"
            | "generator_expression"
            | "function_definition"
            | "lambda"
    )
}

/// Where the code of a function that runs after the test is, and each call that hands a function to
/// `addfinalizer` or `addCleanup`, with that function's name. A test's own `yield` is no fixture's.
fn after_test<'t>(
    body: Node<'t>,
    source: &str,
    helper: bool,
) -> (Ranges, Vec<(Node<'t>, Node<'t>)>) {
    let (mut late, mut given) = (Vec::new(), Vec::new());
    let text = &source[body.byte_range()];
    let mut yields = helper && text.contains("yield");
    if !yields && !text.contains("addfinalizer") && !text.contains("Cleanup") {
        return (late, given);
    }
    for n in own_code(body) {
        if n.kind() == "yield" && yields {
            yields = false;
            late.push(n.end_byte()..body.end_byte());
        }
        let cleanup = |n| {
            matches!(
                call_name(n, source),
                "addfinalizer"
                    | "addCleanup"
                    | "addAsyncCleanup"
                    | "addClassCleanup"
                    | "addModuleCleanup"
            )
        };
        if n.kind() == "call" && cleanup(n) {
            late.push(n.byte_range());
            let first = positional(n).into_iter().next();
            let named = first.filter(|f| matches!(f.kind(), "identifier" | "attribute"));
            given.extend(named.map(|f| (n, f)));
        }
    }
    (late, given)
}

/// Whether an error in the body of this statement can't fail the test: a `try` with an `except`
/// that neither raises nor fails, or a `with` that expects or drops the error.
fn catches_crash(node: Node, source: &str) -> bool {
    let fails = |n: &Node| match n.kind() {
        "raise_statement" | "assert_statement" => true,
        "call" => call_name(*n, source) == "fail",
        _ => false,
    };
    matches!(node.kind(), "try_statement" | "with_statement")
        && children(node).iter().any(|part| match part.kind() {
            "except_clause" => !expected::own_code(*part).iter().any(fails),
            "with_clause" => ["raises(", "assertRaises", "suppress("]
                .iter()
                .any(|name| source[part.byte_range()].contains(name)),
            _ => false,
        })
}

/// A call that is only a way to write a value: `dict(a=1)`, `"{}".format(x)`, or a `print`.
fn only_writes(call: Node, callee: &str) -> bool {
    match callee {
        "print" => true,
        "dict" | "list" | "set" | "tuple" => positional(call).is_empty(),
        _ => {
            let object = call.child_by_field_name("function");
            let object = object.and_then(|f| f.child_by_field_name("object"));
            object.is_some_and(|o| matches!(o.kind(), "string" | "concatenated_string"))
        }
    }
}

/// The decorators of a test that can make it fail, as `@name`: not a mark or a skip, which only
/// say when it runs, but `filterwarnings("error")` does more.
fn failing_decorators(def: Node, ctx: &Ctx) -> Vec<String> {
    let Some(wrapper) = def.parent().filter(|p| p.kind() == "decorated_definition") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for decorator in children(wrapper).iter().filter(|c| c.kind() == "decorator") {
        let written = ctx.source[decorator.byte_range()].trim_start_matches('@');
        let name = written.split('(').next().unwrap_or(written).trim();
        // `slow = pytest.mark.slow`, then `@slow`
        let text = ctx.values.assigned(name).unwrap_or(written);
        let head = text.split('(').next().unwrap_or(text);
        let fails = if head.contains("mark.") {
            head.ends_with("filterwarnings")
                && (text.contains("(\"error") || text.contains("('error"))
        } else {
            let lower = head.to_lowercase();
            !lower.contains("skip")
                && !lower.contains("expectedfailure")
                && !ctx.named.contains_key(name)
        };
        if fails {
            out.push(format!("@{name}"));
        }
    }
    out
}

type Ranges = Vec<std::ops::Range<usize>>;

/// The code in `root` whose assertions (`found`) don't check what they say, as three lists:
/// - it never runs (`if False:`, `while 0:`, `for x in []:`, what follows a `raise` or `break`);
/// - a failed assertion in it goes nowhere (`except AssertionError: pass`,
///   `contextlib.suppress(AssertionError)`, see `swallows`);
/// - it must fail (`with pytest.raises(AssertionError):`), so it checks the opposite.
fn dead_code(root: Node, source: &str, found: &[Node]) -> (Ranges, Ranges, Ranges) {
    let (mut dead, mut swallowed, mut inverted) = (Vec::new(), Vec::new(), Vec::new());
    // A list, not recursion: code nested 50,000 deep would run out of stack.
    let mut todo = vec![root];
    while let Some(node) = todo.pop() {
        let field = |name: &str| node.child_by_field_name(name);
        let never = |c: Node| {
            let text = &source[c.byte_range()];
            always(c, false, source) || matches!(text, "TYPE_CHECKING" | "typing.TYPE_CHECKING")
        };
        match node.kind() {
            "if_statement" | "elif_clause" => {
                if field("condition").is_some_and(never) {
                    dead.extend(field("consequence").map(|b| b.byte_range()));
                }
                if field("condition").is_some_and(|c| always(c, true, source)) {
                    let mut cursor = node.walk();
                    let others = node.children_by_field_name("alternative", &mut cursor);
                    dead.extend(others.map(|b| b.byte_range()));
                }
            }
            "while_statement" if field("condition").is_some_and(never) => {
                dead.extend(field("body").map(|b| b.byte_range()));
            }
            "for_statement" if field("right").is_some_and(|r| always(r, false, source)) => {
                dead.extend(field("body").map(|b| b.byte_range()));
            }
            "try_statement" => {
                let caught = swallows(node, source);
                let body = field("body").filter(|b| caught.is_some() && ends_in_checks(*b, found));
                match caught.as_deref() {
                    Some("AssertionError" | "Exception") => &mut swallowed,
                    _ => &mut dead,
                }
                .extend(body.map(|b| b.byte_range()));
            }
            "with_statement" => {
                let items = node.named_child(0).filter(|c| c.kind() == "with_clause");
                let body = field("body");
                for item in items.map_or(Vec::new(), children) {
                    // `raises(...)`, or the same with `as e`.
                    let value = item.child_by_field_name("value").map(|v| match v.kind() {
                        "as_pattern" => v.named_child(0).unwrap_or(v),
                        _ => v,
                    });
                    let Some(call) = value.filter(|v| v.kind() == "call") else {
                        continue;
                    };
                    let caught = positional(call)
                        .iter()
                        .find_map(|a| catches(&source[a.byte_range()]));
                    let ranges = match (call_name(call, source), caught) {
                        (_, None) => continue,
                        ("suppress", Some("BaseException")) => &mut dead,
                        ("suppress", _) => &mut swallowed,
                        ("raises" | "assertRaises" | "assertRaisesRegex", _) => &mut inverted,
                        _ => continue,
                    };
                    let body = body.filter(|b| {
                        call_name(call, source) != "suppress" || ends_in_checks(*b, found)
                    });
                    ranges.extend(body.map(|b| b.byte_range()));
                }
            }
            // `lambda: self.assertEqual(a, b)` on a line of its own is never called.
            "expression_statement"
                if node
                    .named_child(0)
                    .is_some_and(|e| matches!(e.kind(), "lambda" | "generator_expression")) =>
            {
                dead.push(node.byte_range());
            }
            // In a test a `return` is a skip, which is reported by itself.
            "block" => {
                let end = node.named_children(&mut node.walk()).find(|s| {
                    matches!(
                        s.kind(),
                        "raise_statement" | "break_statement" | "continue_statement"
                    )
                });
                dead.extend(end.map(|e| e.end_byte()..node.end_byte()));
            }
            _ => {}
        }
        todo.extend(node.named_children(&mut node.walk()));
    }
    (dead, swallowed, inverted)
}

/// Children that aren't comments or a `\` at a line end, which the parser puts among them.
pub(crate) fn children(node: Node) -> Vec<Node> {
    node.named_children(&mut node.walk())
        .filter(|c| !matches!(c.kind(), "comment" | "line_continuation"))
        .collect()
}

/// The widest exception named in the text of an `except` or an argument that a failed `assert`
/// raises. `requests.Exception` is another one.
fn catches(text: &str) -> Option<&'static str> {
    ["BaseException", "Exception", "AssertionError"]
        .into_iter()
        .find(|e| {
            text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '.')))
                .any(|w| w.strip_prefix("builtins.").unwrap_or(w) == *e)
        })
}

/// Whether nothing in the block tells that its checks passed: from the first one on it only
/// checks. In a retry (`assert x; return`, then `pytest.fail()` after the loop) or with a flag
/// (`assert x; ok = True`) a failure still counts. Without an assertion of its own, a call at
/// the end (`check(x)`) is taken for the check.
/// shortcut: a swallowed check with other code after it still counts, see brain/maps/blind-spots.md
fn ends_in_checks(block: Node, found: &[Node]) -> bool {
    let statements = children(block);
    let checks = |s: &Node| {
        let range = s.byte_range();
        found.iter().any(|a| range.contains(&a.start_byte()))
    };
    let first = statements.iter().position(checks);
    let rest = &statements[first.unwrap_or(statements.len().saturating_sub(1))..];
    let mut todo = rest.to_vec();
    while let Some(node) = todo.pop() {
        if matches!(
            node.kind(),
            "return_statement"
                | "break_statement"
                | "continue_statement"
                | "assignment"
                | "augmented_assignment"
                | "named_expression"
        ) {
            return false;
        }
        todo.extend(children(node));
    }
    match first {
        Some(_) => rest.iter().all(checks),
        None => rest.iter().all(|s| s.kind() == "expression_statement"),
    }
}

/// What a `try` catches when it hides a failed assertion in its body: the first handler that
/// catches one only passes or prints; a bare `except:` catches `BaseException`. With an `else`,
/// the failure is what the test wants (`except AssertionError: pass` / `else: pytest.fail()`).
fn swallows(node: Node, source: &str) -> Option<String> {
    let parts = children(node);
    if parts.iter().any(|p| p.kind() == "else_clause") {
        return None;
    }
    let handlers = parts.iter().filter(|p| p.kind() == "except_clause");
    let (caught, block) = handlers
        .filter_map(|h| {
            let block = children(*h).into_iter().find(|c| c.kind() == "block")?;
            let head = &source[h.start_byte()..block.start_byte()];
            let head = head.split('#').next().unwrap_or(head).trim();
            let caught = match head {
                "except:" | "except" => Some("BaseException"),
                _ => catches(head),
            };
            Some((caught?.to_string(), block))
        })
        .next()?;
    let quiet = |s: &Node| match s.kind() {
        "pass_statement" => true,
        // Not `problems.append(...)`, which something may look at later.
        "expression_statement" => s.named_child(0).is_some_and(|e| {
            matches!(e.kind(), "string" | "ellipsis")
                || e.kind() == "call"
                    && only_tells(e, source)
                    && !matches!(call_name(e, source), "append")
        }),
        _ => false,
    };
    children(block).iter().all(quiet).then_some(caught)
}

/// The statement of a block that always leaves the function: a `return`, or an `if True:` with
/// one in it.
fn always_returns<'t>(block: Node<'t>, source: &str) -> Option<Node<'t>> {
    let mut cursor = block.walk();
    block.named_children(&mut cursor).find(|n| match n.kind() {
        "return_statement" => true,
        "if_statement" => {
            let always = n
                .child_by_field_name("condition")
                .is_some_and(|c| match c.kind() {
                    "integer" => &source[c.byte_range()] != "0",
                    kind => kind == "true",
                });
            let body = n.child_by_field_name("consequence");
            always && body.is_some_and(|b| always_returns(b, source).is_some())
        }
        _ => false,
    })
}

/// What a call into a Python file can reach.
#[derive(Default)]
pub struct Code {
    /// Its functions and methods, by the same ids as tests (`check`, `TestPay::check`).
    pub functions: HashMap<String, Func>,
    /// Its classes, with their base classes as written.
    pub classes: HashMap<String, Vec<String>>,
    /// What is written above each decorated class: `@mock.patch("pay.Gateway", FakeGateway)`.
    pub above: HashMap<String, String>,
    /// Those that can skip what inherits them, or say whether pytest collects it (`class_skips`).
    pub class_skips: HashMap<String, (usize, Option<bool>)>,
    /// What cases each of its functions, and each name it assigns, can give a `parametrize` or a loop.
    pub sources: HashMap<String, Source>,
    /// What the module itself (``) and each class (`TestPay::`) fakes around its tests, with their
    /// autouse fixtures.
    pub around: HashMap<String, Fakes>,
    /// The fixtures with another name than their function's, by it: `@pytest.fixture(name="cart")`.
    pub renamed: HashMap<String, String>,
    /// What stands around the code of a function or class, by its id: `guard` for `@guard`, and for
    /// `with guard(): yield` in a fixture.
    pub wraps: HashMap<String, Vec<String>>,
}

/// `Code::wraps` of one definition, which is `statement` with its decorators.
fn wraps(statement: Node, body: Node, source: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut add = |n: Node| {
        let call = n.child_by_field_name("function").unwrap_or(n);
        out.push(source[call.byte_range()].to_string());
    };
    for d in children(statement) {
        if d.kind() == "decorator" {
            d.named_child(0).into_iter().for_each(&mut add);
        }
    }
    if source[body.byte_range()].contains("yield") {
        let nodes = own_code(body);
        let yields: Vec<usize> = nodes
            .iter()
            .filter(|n| n.kind() == "yield")
            .map(|n| n.start_byte())
            .collect();
        for with in nodes.iter().filter(|n| n.kind() == "with_statement") {
            if yields.iter().any(|y| with.byte_range().contains(y)) {
                let items = own_code(*with).into_iter();
                let items = items.take_while(|n| n.kind() != "block");
                items.filter(|n| n.kind() == "call").for_each(&mut add);
            }
        }
    }
    out
}

/// The skips a function of test code can make for a test that reaches it, and the number of
/// conditions they are under. Not `sys.exit()`: pytest fails the test that calls it.
fn shared_skips(
    whole: Node,
    def: Node,
    body: Node,
    source: &str,
) -> Result<(usize, usize), String> {
    let text = &source[whole.byte_range()];
    // `cls.__test__ = hasattr(cls, "endpoint")`: pytest doesn't collect the ones without.
    let name = def.child_by_field_name("name");
    let of_subclasses = name.is_some_and(|n| &source[n.byte_range()] == "__init_subclass__");
    let collects = of_subclasses && text.contains("__test__");
    let unrun = unrun(def, body, source)
        + match of_subclasses {
            true => strips(body, source, false),
            false => strips(body, source, true),
        };
    if !may_skip(text) {
        return Ok((usize::from(collects) + unrun, 0));
    }
    let skips = SKIPS.as_ref().map_err(|e| e.clone())?;
    let marks = MARKS.as_ref().map_err(|e| e.clone())?;
    let found = skips.iter().flat_map(|query| matches(query, body, source));
    let found = found.filter_map(|m| m.get("skip").copied()).filter(|n| {
        let text = &source[n.byte_range()];
        !["sys.", "exit", "raise SystemExit"]
            .iter()
            .any(|exit| text.starts_with(exit))
    });
    let found: Vec<Node> = found.collect();
    let mut conditions: usize = found.iter().map(|n| conditions(*n, body, source)).sum();
    // `setattr(cls, name, unittest.skip("flaky")(test))`
    let mut marked = match of_subclasses {
        true => skip_marks(marks, body, source),
        false => 0,
    };
    for decorator in children(whole).iter().filter(|d| d.kind() == "decorator") {
        marked += skip_marks(marks, *decorator, source);
        // `@pytest.mark.skipif(sys.platform == "win32", reason="...")`
        let call = decorator.named_child(0).filter(|c| c.kind() == "call");
        let first = call.and_then(|c| positional(c).first().copied());
        let last = call.map_or("", |c| last(call_name(c, source)));
        if let (Some(first), "skipif" | "skipIf" | "skipUnless") = (first, last) {
            // `skipif("sys.platform == 'win32'")`: pytest evaluates the text.
            let text = source[first.byte_range()].trim_matches(['"', '\'']);
            conditions += match first.kind() {
                "string" if text == "True" => 0,
                "string" => 1 + text.matches(" and ").count(),
                _ => conjuncts(first, source),
            };
        }
    }
    let skips = found.len() + marked + usize::from(collects) + unrun;
    Ok((skips, conditions))
}

/// The places in `node` that take a test away from a class or an instance: `delattr(cls, name)`,
/// `setattr(cls, name, None)`, `cls.test_total = None`, `del cls.test_total`. Only those that surely
/// are about tests if `named`: `setattr(self, name, None)` is common in other code.
fn strips(node: Node, source: &str, named: bool) -> usize {
    let whole = &source[node.byte_range()];
    if !["attr", "test"].iter().any(|word| whole.contains(word)) {
        return 0;
    }
    let text = |n: Node| &source[n.byte_range()];
    let nothing =
        |n: Node| matches!(n.kind(), "none" | "false" | "lambda") || text(n) == "NotImplemented";
    let of_test = |n: Node| {
        let name = text(n).trim_start_matches(['f', '"', '\'']);
        match n.kind() {
            "string" => name.starts_with("test"),
            _ => !named || name.contains("_testMethod"),
        }
    };
    let a_test = |n: Node| n.kind() == "attribute" && last(text(n)).starts_with("test");
    let mut count = 0;
    let mut todo = vec![node];
    while let Some(n) = todo.pop() {
        let field = |name| n.child_by_field_name(name);
        let strips = match n.kind() {
            "call" => match (call_name(n, source), positional(n).as_slice()) {
                ("delattr" | "__delattr__", [.., name]) => of_test(*name),
                ("setattr" | "__setattr__", [.., name, value]) => of_test(*name) && nothing(*value),
                _ => false,
            },
            "assignment" => {
                field("left").is_some_and(a_test) && field("right").is_some_and(nothing)
            }
            "delete_statement" => children(n).into_iter().any(a_test),
            _ => false,
        };
        count += usize::from(strips);
        todo.extend(children(n));
    }
    count
}

/// How often a class's own `run`, which unittest and pytest call for each test, may leave the test
/// out or hide that it failed: it returns before `super().run(result)`, never gets there, gives it
/// another result, or drops the error. The same for `__call__` and `_callTestMethod`.
fn unrun(def: Node, body: Node, source: &str) -> usize {
    let text = |n: Node| &source[n.byte_range()];
    let name = def.child_by_field_name("name").map_or("", text);
    let class = std::iter::successors(def.parent(), Node::parent)
        .find(|n| !matches!(n.kind(), "decorated_definition" | "block"));
    // A class without a base is no test case, only something with a `run` of its own.
    let extends = |c: Node| c.child_by_field_name("superclasses").is_some();
    if !RUNNERS.contains(&name) || !class.is_some_and(extends) {
        return 0;
    }
    // `def run(self, result=None)`, not a helper such as `def run(self, *command)`.
    let given = def.child_by_field_name("parameters");
    let given = given.map_or(Vec::new(), children);
    let result = match given.as_slice() {
        [_, p] if name == "_callTestMethod" => text(*p),
        [_, p, rest @ ..] if p.kind().ends_with("default_parameter") => {
            let none = p.child_by_field_name("value");
            let none = none.is_some_and(|v| v.kind() == "none");
            match p.child_by_field_name("name") {
                Some(n) if none && rest.iter().all(|r| r.kind().contains("splat")) => text(n),
                _ => return 0,
            }
        }
        [_, p] if text(*p) == "result" => "result",
        [_, p, ..] if p.kind() == "list_splat_pattern" && text(body).contains("super()") => {
            text(*p)
        }
        _ => return 0,
    };
    let result = result.split(':').next().unwrap_or(result);
    let nodes = expected::own_code(body);
    let runs = |n: &Node| {
        n.kind() == "call"
            && match call_name(*n, source) {
                // `run(Wrapped(result))` can hear a failure as something else.
                called if RUNNERS.contains(&called) => {
                    let given = n
                        .child_by_field_name("arguments")
                        .map_or(Vec::new(), children);
                    given.into_iter().any(|a| match a.kind() {
                        "keyword_argument" => {
                            a.child_by_field_name("value").map(text) == Some(result)
                        }
                        "boolean_operator" => text(a).starts_with(result),
                        _ => text(a).trim_start_matches('*') == result.trim_start_matches('*'),
                    })
                }
                called => name == "_callTestMethod" && called == result,
            }
    };
    let calls: Vec<Node> = nodes.iter().filter(|n| runs(n)).copied().collect();
    let sure = calls.iter().find(|c| conditions(**c, body, source) == 0);
    let early = nodes.iter().filter(|n| {
        n.kind() == "return_statement"
            && !calls
                .iter()
                .any(|c| n.byte_range().contains(&c.start_byte()))
            && sure.is_none_or(|s| n.start_byte() < s.start_byte())
    });
    let early = early.count();
    let hidden = nodes.iter().filter(|n| {
        n.kind() == "try_statement"
            && catches_crash(**n, source)
            && calls
                .iter()
                .any(|c| n.byte_range().contains(&c.start_byte()))
    });
    let left_out = match (sure, calls.len()) {
        (Some(_), _) => early,
        (None, 0 | 1) => early.max(1),
        (None, _) => early,
    };
    left_out + hidden.count()
}

/// The methods unittest runs each test through.
pub const RUNNERS: [&str; 3] = ["run", "__call__", "_callTestMethod"];

/// How many conditions must hold for `node` to run in `body`: those of each `if` around it, and
/// each `return` or `assert` it comes after.
fn conditions(node: Node, body: Node, source: &str) -> usize {
    let mut count = 0;
    let mut at = node;
    while at.id() != body.id() {
        let Some(parent) = at.parent() else { break };
        match parent.kind() {
            "if_statement" | "elif_clause" | "while_statement" => {
                count += parent
                    .child_by_field_name("condition")
                    .map_or(0, |c| conjuncts(c, source));
            }
            "except_clause" | "case_clause" | "conditional_expression" | "boolean_operator" => {
                count += 1;
            }
            "block" => {
                let above = children(parent).into_iter();
                let above = above.take_while(|c| c.start_byte() < at.start_byte());
                count += above
                    .filter(|c| match c.kind() {
                        "if_statement" => returns(*c, source) > 0,
                        kind => kind == "assert_statement",
                    })
                    .count();
            }
            _ => {}
        }
        at = parent;
    }
    count
}

/// The parts of a condition that must all hold.
fn conjuncts(condition: Node, source: &str) -> usize {
    let condition = unwrap(condition);
    let and = condition
        .child_by_field_name("operator")
        .is_some_and(|o| condition.kind() == "boolean_operator" && o.kind() == "and");
    let sides = ["left", "right"].map(|side| condition.child_by_field_name(side));
    match (always(condition, true, source), and, sides) {
        (true, ..) => 0,
        (_, true, [Some(left), Some(right)]) => conjuncts(left, source) + conjuncts(right, source),
        _ => 1,
    }
}

/// `failureException = unittest.SkipTest`: every failed `self.assertEqual()` of the class skips.
fn failure_is_skip(statement: Node, source: &str) -> bool {
    source[statement.byte_range()]
        .split_once('=')
        .is_some_and(|(left, right)| {
            left.trim() == "failureException" && skip_exception(right.trim())
        })
}

/// The skip marks a class hands down to those that inherit it (`@unittest.skip`, `pytestmark`), and
/// what its `__test__` says: only a plain `True` surely lets pytest collect them.
fn class_skips(whole: Node, class: Node, source: &str) -> Result<(usize, Option<bool>), String> {
    let collects = flag(class, source).map(|value| value == "True");
    if !may_skip(&source[whole.byte_range()]) {
        return Ok((0, collects));
    }
    let marks = MARKS.as_ref().map_err(|e| e.clone())?;
    let decorators = children(whole).into_iter();
    let decorators = decorators.filter(|d| d.kind() == "decorator");
    let values = members(class).into_iter().filter_map(|(statement, _)| {
        let assignment = statement.named_child(0)?;
        let left = assignment.child_by_field_name("left")?;
        let right = assignment.child_by_field_name("right")?;
        (&source[left.byte_range()] == "pytestmark").then_some(right)
    });
    let found = decorators.chain(values);
    let found: usize = found.map(|n| skip_marks(marks, n, source)).sum();
    let fails = members(class).into_iter();
    let fails = fails.filter(|(statement, _)| failure_is_skip(*statement, source));
    Ok((found + fails.count(), collects))
}

fn code(root: Node, source: &str) -> Result<Code, String> {
    let assertions = ASSERTIONS.as_ref().map_err(|e| e.clone())?;
    let mut out = Code::default();
    let names = OwnNames::new(root, source);
    // `for name in SLOW: setattr(TestCart, name, None)` after the class.
    let mut stripped: Vec<Node> = Vec::new();
    let mut scopes = vec![(root, String::new())];
    while let Some((scope, prefix)) = scopes.pop() {
        let mut statements = Vec::new();
        flatten(scope, source, 0, &mut statements);
        for (statement, conditions) in statements {
            if let Some(a) = statement
                .named_child(0)
                .filter(|a| matches!(a.kind(), "assignment" | "augmented_assignment"))
                && let (Some(left), Some(right)) = (
                    a.child_by_field_name("left"),
                    a.child_by_field_name("right"),
                )
            {
                let id = format!("{prefix}{}", &source[left.byte_range()]);
                let mut found = case_source(right, source);
                // `CASES += [...]` adds to what it had, under an `if` maybe not every time.
                if a.kind() == "augmented_assignment" {
                    let gates = if conditions > 0 { found.written().0 } else { 0 };
                    found.gates = found.gates.saturating_add(gates);
                    found.add(out.sources.remove(&id).unwrap_or_default());
                }
                out.sources.insert(id, found);
            }
            // `TestCart.test_total = None` is in `Class::dropped`.
            let assigns = |n: Node| n.kind() == "assignment";
            if matches!(statement.kind(), "expression_statement" | "for_statement")
                && !statement.named_child(0).is_some_and(assigns)
                && strips(statement, source, false) > 0
            {
                stripped.push(statement);
            }
            if conditions == 0 && statement.kind() == "expression_statement" {
                let around = out.around.entry(prefix.clone()).or_default();
                around.read(statement, source);
            }
            // A name given a new value after its `def` is no longer that function.
            if conditions == 0 {
                for import in imported(statement, source) {
                    let id = format!("{prefix}{}", import.local);
                    out.functions.remove(&id);
                    out.sources.remove(&id);
                }
            }
            if conditions == 0
                && let Some((name, value)) = assigned(statement, source)
            {
                let id = format!("{prefix}{name}");
                // `MissingRow = type("MissingRow", (SkipTest,), {})`
                if let [_, bases, _] = positional(value).as_slice()
                    && call_text(value, source) == "type"
                {
                    let bases = children(*bases).into_iter();
                    let bases = bases.map(|b| source[b.byte_range()].to_string());
                    out.classes.insert(id.clone(), bases.collect());
                }
                match value.kind() {
                    "lambda" => {
                        if let Some(body) = value.child_by_field_name("body") {
                            let mut f =
                                func(body, source, assertions, &HashSet::new(), true, &names);
                            f.noop = !has_call(body);
                            out.functions.insert(id, f);
                        }
                    }
                    "identifier" | "attribute" if source[value.byte_range()] != *name => {
                        let call = Call {
                            callee: source[value.byte_range()].to_string(),
                            check: None,
                            checking: true,
                            inverted: false,
                            caught: false,
                            rounds: None,
                            unsure: false,
                        };
                        let calls = vec![call];
                        let f = Func {
                            calls,
                            text: source[statement.byte_range()].into(),
                            ..Default::default()
                        };
                        out.functions.insert(id, f);
                    }
                    // `check = retry(check)` still runs it.
                    _ if mentions(&source[value.byte_range()], name).is_empty() => {
                        out.functions.remove(&id);
                    }
                    _ => {}
                }
            }
            let def = match statement.kind() {
                "decorated_definition" => statement.child_by_field_name("definition"),
                _ => Some(statement),
            };
            let Some(def) = def else { continue };
            let (Some(name), Some(body)) = (
                def.child_by_field_name("name"),
                def.child_by_field_name("body"),
            ) else {
                continue;
            };
            let id = format!("{prefix}{}", &source[name.byte_range()]);
            let around = wraps(statement, body, source);
            if !around.is_empty() {
                out.wraps.insert(id.clone(), around);
            }
            if def.kind() == "function_definition" {
                // Which calls are hollow is settled where they're resolved: a base class's
                // empty `assert_x` can be overridden.
                let mut f = func(body, source, assertions, &HashSet::new(), true, &names);
                (f.skips, f.conditions) = shared_skips(statement, def, body, source)?;
                let marks = MARKS.as_ref().map_err(|e| e.clone())?;
                f.strips = strips(body, source, false)
                    + skip_marks(marks, body, source)
                    + usize::from(source[body.byte_range()].contains("__test__"));
                if source[name.byte_range()].to_lowercase().contains("setup") {
                    for n in own_code(body).iter().filter(|n| n.kind() == "assignment") {
                        if let Some(left) = n.child_by_field_name("left")
                            && let Some(("self" | "cls", name)) =
                                source[left.byte_range()].split_once('.')
                            && let Some(right) = n.child_by_field_name("right")
                        {
                            let found = case_source(right, source);
                            out.sources.insert(format!("{prefix}{name}"), found);
                        }
                    }
                }
                let fixture = statement
                    .named_children(&mut statement.walk())
                    .any(|d| d.kind() == "decorator" && source[d.byte_range()].contains("fixture"));
                out.sources.insert(id.clone(), case_source(body, source));
                let name = &source[name.byte_range()];
                let above = &source[statement.start_byte()..def.start_byte()];
                if above.contains("autouse=True") {
                    let around = out.around.entry(prefix.clone()).or_default();
                    around.fixtures.push(name.to_string());
                }
                if fixture && let Some((_, given)) = above.split_once("name=") {
                    let mut parts = given.split(['"', '\'']);
                    if parts.next() == Some("")
                        && let Some(given) = parts.next()
                    {
                        out.renamed.insert(format!("{prefix}{given}"), id.clone());
                    }
                }
                out.functions.insert(id, f);
            } else if def.kind() == "class_definition" {
                let bases = def
                    .child_by_field_name("superclasses")
                    .map_or(Vec::new(), |list| {
                        list.named_children(&mut list.walk())
                            .map(|b| source[b.byte_range()].to_string())
                            .collect()
                    });
                let around = out.around.entry(format!("{id}::")).or_default();
                around.decorators(def, source);
                scopes.push((body, format!("{id}::")));
                if def != statement {
                    let above = &source[statement.start_byte()..def.start_byte()];
                    out.above.insert(id.clone(), above.to_string());
                }
                let skips = class_skips(statement, def, source)?;
                if skips != (0, None) {
                    out.class_skips.insert(id.clone(), skips);
                }
                out.classes.insert(id, bases);
            }
        }
    }
    for statement in stripped {
        let text = &source[statement.byte_range()];
        for class in out.classes.keys() {
            if !mentions(text, last(class)).is_empty() {
                out.class_skips.entry(class.clone()).or_default().0 += 1;
            }
        }
    }
    Ok(out)
}

/// The name and value of a plain `name = value` statement.
fn assigned<'t, 's>(statement: Node<'t>, source: &'s str) -> Option<(&'s str, Node<'t>)> {
    let assignment = statement
        .named_child(0)
        .filter(|a| statement.kind() == "expression_statement" && a.kind() == "assignment")?;
    let name = assignment
        .child_by_field_name("left")
        .filter(|l| l.kind() == "identifier")?;
    let value = assignment.child_by_field_name("right")?;
    Some((&source[name.byte_range()], value))
}

/// A file whose functions can hold a test's checks: a test file by its usual names, a
/// conftest.py, or any file in a `test` or `tests` folder. An `assert` in the code under test
/// is not a check, nor one in a library's own `testing` module (tornado's `self.wait()`).
pub fn test_code(path: &str) -> bool {
    let mut parts = path.rsplit('/');
    let file = parts.next().unwrap_or(path);
    matches!(file, "conftest.py" | "test.py" | "tests.py")
        || file.starts_with("test_")
        || file.ends_with("_test.py")
        || parts.any(|d| matches!(d, "test" | "tests"))
}

/// A file whose classes can hold tests that test files inherit: test code, or a package's own
/// test kit (`zarr/testing/store.py`), which `test_code` leaves out for its assertions. Not the
/// code under test: `class TestClient(Client)` doesn't make `Client.test_connection` a test.
pub fn shared_test_code(path: &str) -> bool {
    test_code(path)
        || path
            .split('/')
            .any(|part| matches!(part, "testing" | "testing.py"))
}

/// The module-level functions and the methods (as `.name`) `source` defines that are named
/// like an assertion (the names `queries/python/assertions.scm` counts) but provably check
/// nothing: no `raise`, no call but to assertions, and no assertion that can fail, a call to
/// another such function not counting (`def assert_ok(x): pass`, `assert True`, a docstring).
fn hollow_in(root: Node, source: &str, assertions: &Query) -> HashSet<String> {
    let mut defs = Vec::new();
    functions(root, source, &mut defs);
    let named: Vec<(String, Node)> = defs
        .iter()
        .filter_map(|d| {
            let name = source[d.child_by_field_name("name")?.byte_range()].to_string();
            let body = d.child_by_field_name("body")?;
            let assertion_like = name.starts_with("assert")
                || name == "fail"
                || name.starts_with("failIf")
                || name.starts_with("failUnless");
            // A def inside a function (a Flask route `def fail()` in a test) is left out, since
            // its name doesn't reach the rest of the file.
            let mut up = d.parent();
            while let Some(n) =
                up.filter(|n| !matches!(n.kind(), "function_definition" | "class_definition"))
            {
                up = n.parent();
            }
            match up.map(|n| n.kind()) {
                None => assertion_like.then_some((name, body)),
                Some("class_definition") => assertion_like.then_some((format!(".{name}"), body)),
                _ => None,
            }
        })
        .collect();
    // Start with all of them hollow and take out each that checks something, until none does;
    // a name counts as real if any definition of it is.
    let mut hollow: HashSet<String> = named.iter().map(|(n, _)| n.clone()).collect();
    loop {
        let real: Vec<String> = named
            .iter()
            .filter(|(name, body)| {
                if !hollow.contains(name) {
                    return false;
                }
                let found = matches(assertions, *body, source);
                let checks: Vec<Node> = found
                    .iter()
                    .filter_map(|m| m.get("assertion"))
                    .copied()
                    .collect();
                may_fail(*body, &checks, source)
                    || checks
                        .iter()
                        .any(|a| !vacuous(*a, source) && !calls_hollow(*a, &hollow, source))
            })
            .map(|(name, _)| name.clone())
            .collect();
        if real.is_empty() {
            return hollow;
        }
        for name in real {
            hollow.remove(&name);
        }
    }
}

/// A `raise`, or a call that isn't one of `checks`: `validate(x)` may raise, and testguard
/// can't tell, so a helper that makes one is given the benefit of the doubt. Not one that only
/// tells (`only_tells`).
fn may_fail(node: Node, checks: &[Node], source: &str) -> bool {
    node.kind() == "raise_statement"
        || (node.kind() == "call" && !checks.contains(&node) && !only_tells(node, source))
        || node
            .named_children(&mut node.walk())
            .any(|n| may_fail(n, checks, source))
}

/// A call that reports something or looks at plain values, and so doesn't fail a test:
/// `warnings.warn(...)`, `logger.error(...)`, `print(...)`, `problems.append(...)`, `len(x)`.
fn only_tells(call: Node, source: &str) -> bool {
    const LOGS: [&str; 7] = [
        "critical",
        "debug",
        "error",
        "exception",
        "info",
        "log",
        "warning",
    ];
    const PLAIN: [&str; 15] = [
        "all",
        "any",
        "dict",
        "enumerate",
        "isinstance",
        "len",
        "list",
        "print",
        "repr",
        "set",
        "sorted",
        "str",
        "tuple",
        "type",
        "zip",
    ];
    let callee = call_text(call, source);
    match callee.rsplit_once('.') {
        Some(("warnings", "warn")) => true,
        Some((object, name)) => {
            object.to_lowercase().contains("log") && LOGS.contains(&name)
                || matches!(
                    name,
                    "append" | "format" | "items" | "join" | "keys" | "values"
                )
        }
        None => callee == "warn" || PLAIN.contains(&callee),
    }
}

/// A call to one of `hollow` by its plain name or as `self.`/`cls.` method; `np.assert_x(...)`
/// is a library's, which testguard can't see, so it still counts.
fn calls_hollow(assertion: Node, hollow: &HashSet<String>, source: &str) -> bool {
    let Some(function) = assertion.child_by_field_name("function") else {
        return false;
    };
    match function.kind() {
        "identifier" => hollow.contains(call_name(assertion, source)),
        "attribute" => {
            function
                .child_by_field_name("object")
                .is_some_and(|o| matches!(&source[o.byte_range()], "self" | "cls"))
                && hollow.contains(&format!(".{}", call_name(assertion, source)))
        }
        _ => false,
    }
}

/// The name a call is made by: `assertEqual` in `self.assertEqual(...)`.
pub(crate) fn call_name<'s>(call: Node, source: &'s str) -> &'s str {
    let function = call.child_by_field_name("function");
    let name = match function {
        Some(f) if f.kind() == "attribute" => f.child_by_field_name("attribute"),
        f => f,
    };
    name.map_or("", |n| &source[n.byte_range()])
}

/// A call's positional arguments.
pub(crate) fn positional(call: Node) -> Vec<Node> {
    let Some(args) = call.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut args = children(args);
    args.retain(|a| a.kind() != "keyword_argument");
    args
}

/// What an assertion checks, written one way for both styles so a move from unittest to
/// pytest (`self.assertEqual(a, b)` to `assert a == b`) or a changed message isn't a change:
/// the condition of an `assert`, or the comparison a unittest method makes; any other call as
/// written. Whitespace runs collapse to one space, and comments and `\` at a line end are left out:
/// on that one line the rest of the check would be part of them. In a string that `\` stays.
fn check_text(assertion: Node, source: &str) -> String {
    let mut apart = Vec::new();
    let mut todo = vec![assertion];
    while let Some(n) = todo.pop() {
        match n.kind() {
            "comment" | "string_content" => apart.push(n),
            _ => todo.extend(n.named_children(&mut n.walk())),
        }
    }
    apart.sort_by_key(|c| c.start_byte());
    // Not by node: the parser gives none for a `\` before a string.
    let code =
        |from: usize, to: usize| source[from..to].replace("\\\r\n", " ").replace("\\\n", " ");
    let text = |n: Node| {
        let (mut out, mut at) = (String::new(), n.start_byte());
        for c in &apart {
            if c.start_byte() >= at && c.end_byte() <= n.end_byte() {
                out.push_str(&code(at, c.start_byte()));
                out.push_str(match c.kind() {
                    "comment" => " ",
                    _ => &source[c.byte_range()],
                });
                at = c.end_byte();
            }
        }
        out + &code(at, n.end_byte())
    };
    let written = if assertion.kind() == "assert_statement" {
        children(assertion)
            .first()
            .map(|n| unwrap(*n))
            .map_or_else(String::new, text)
    } else {
        // `assertEqual(x, a and b)` isn't `x == a and b`.
        let whole = |n: Node| match n.kind() {
            "boolean_operator"
            | "not_operator"
            | "comparison_operator"
            | "conditional_expression"
            | "named_expression"
            | "lambda" => format!("({})", text(n)),
            _ => text(n),
        };
        let args = positional(assertion);
        let first = args.first().map_or_else(String::new, |a| text(*a));
        let args: Vec<String> = args.into_iter().map(whole).collect();
        let op = match call_name(assertion, source) {
            "assertEqual" | "assertEquals" | "failUnlessEqual" => "==",
            "assertNotEqual" | "assertNotEquals" | "failIfEqual" => "!=",
            "assertIs" => "is",
            "assertIsNot" => "is not",
            "assertIn" => "in",
            "assertNotIn" => "not in",
            "assertTrue" | "assert_" | "failUnless" => "true",
            "assertIsNone" => "none",
            _ => "",
        };
        match (op, args.as_slice()) {
            ("true", [_, ..]) => first,
            ("none", [a, ..]) => format!("{a} is None"),
            (op, [a, b, ..]) if !op.is_empty() => format!("{a} {op} {b}"),
            _ => text(assertion),
        }
    };
    written.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `(x)` as `x`.
pub(crate) fn unwrap(node: Node) -> Node {
    match node.kind() {
        "parenthesized_expression" => children(node).first().map_or(node, |n| unwrap(*n)),
        _ => node,
    }
}

/// An assertion that can't fail, so it checks nothing: `assert True`, `assert (x, "msg")`,
/// `assert x == x`, `self.assertTrue(1)`, `self.assertEqual(a, a)`. Operands with a call in
/// them aren't the same value twice (`f() == f()` tests that `f` is stable).
fn vacuous(assertion: Node, source: &str) -> bool {
    if assertion.kind() == "assert_statement" {
        return children(assertion)
            .first()
            .is_some_and(|c| always(*c, true, source));
    }
    let name = call_name(assertion, source);
    let lower = name.to_lowercase();
    match positional(assertion).as_slice() {
        [a, ..] if matches!(name, "assertTrue" | "assert_" | "failUnless") => {
            always(*a, true, source)
        }
        [a, ..] if matches!(name, "assertFalse" | "failIf") => always(*a, false, source),
        [a, b, ..] => {
            (lower.contains("equal") || name == "assertIs")
                && !lower.contains("not")
                && same_value(*a, *b, source)
        }
        _ => false,
    }
}

/// Whether `node` is always truthy (`want` true) or always falsy (`want` false), from literals.
pub(crate) fn always(node: Node, want: bool, source: &str) -> bool {
    let text = &source[node.byte_range()];
    let children = children(node);
    match node.kind() {
        "true" => want,
        "false" | "none" => !want,
        "integer" => {
            let digits = text.replace('_', "").to_lowercase();
            let parsed = match digits.get(..2) {
                Some("0x") => u128::from_str_radix(&digits[2..], 16),
                Some("0o") => u128::from_str_radix(&digits[2..], 8),
                Some("0b") => u128::from_str_radix(&digits[2..], 2),
                _ => digits.parse::<u128>(),
            };
            parsed.is_ok_and(|n| (n != 0) == want)
        }
        "string" => {
            let empty = !children.iter().any(|c| {
                matches!(
                    c.kind(),
                    "string_content" | "interpolation" | "escape_sequence"
                )
            });
            empty != want
        }
        "tuple" | "list" | "dictionary" | "set" => children.is_empty() != want,
        // An object, whatever is written in it.
        "lambda" | "generator_expression" => want,
        "parenthesized_expression" => children.first().is_some_and(|c| always(*c, want, source)),
        "not_operator" => children.first().is_some_and(|c| always(*c, !want, source)),
        "boolean_operator" => {
            let op = node.child(1).map_or("", |o| &source[o.byte_range()]);
            let (a, b) = match (children.first(), children.get(1)) {
                (Some(a), Some(b)) => (*a, *b),
                _ => return false,
            };
            // `x or True` is always true; `x and False` always false.
            match (op, want) {
                ("or", true) | ("and", false) => always(a, want, source) || always(b, want, source),
                _ => always(a, want, source) && always(b, want, source),
            }
        }
        "comparison_operator" if children.len() == 2 && node.child_count() == 3 => {
            let op = node.child(1).map_or("", |o| &source[o.byte_range()]);
            let number = |n: Node| source[n.byte_range()].parse::<u64>();
            if let (Ok(a), Ok(b)) = (number(children[0]), number(children[1])) {
                return match op {
                    "==" => (a == b) == want,
                    "!=" => (a != b) == want,
                    "<" => (a < b) == want,
                    ">" => (a > b) == want,
                    "<=" => (a <= b) == want,
                    ">=" => (a >= b) == want,
                    _ => false,
                };
            }
            want && matches!(op, "==" | "is" | "<=" | ">=")
                && same_value(children[0], children[1], source)
        }
        _ => false,
    }
}

/// The same text on both sides, with no call in it.
fn same_value(a: Node, b: Node, source: &str) -> bool {
    source[a.byte_range()] == source[b.byte_range()] && !has_call(a)
}

fn has_call(node: Node) -> bool {
    let mut cursor = node.walk();
    node.kind() == "call" || node.named_children(&mut cursor).any(has_call)
}

/// Whether `name` is used in `node` outside `skip` (the def itself): any identifier but a bare statement.
fn uses_name(node: Node, name: &str, skip: std::ops::Range<usize>, source: &str) -> bool {
    if skip.contains(&node.start_byte()) && node.end_byte() <= skip.end {
        return false;
    }
    // A bare `check` on a line of its own does nothing, so it isn't a use.
    if node.kind() == "identifier"
        && &source[node.byte_range()] == name
        && node
            .parent()
            .is_none_or(|p| p.kind() != "expression_statement")
    {
        return true;
    }
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .any(|c| uses_name(c, name, skip.clone(), source))
}

/// Every function definition in `node`, at any depth.
fn functions<'t>(node: Node<'t>, source: &str, out: &mut Vec<Node<'t>>) {
    definitions(
        node,
        "function_definition",
        &places(node, "def", source),
        out,
    );
}

/// Every node of `kind` in `node`, at any depth. `at` is where the keyword each one starts with
/// stands (`places`).
fn definitions<'t>(node: Node<'t>, kind: &str, at: &[usize], out: &mut Vec<Node<'t>>) {
    if !holds(node, at) {
        return;
    }
    if node.kind() == kind {
        out.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        definitions(child, kind, at, out);
    }
}

/// What `queries/python/tests.scm` finds for each class.
fn class_matches<'t>(
    root: Node<'t>,
    source: &str,
) -> Result<Vec<HashMap<String, Node<'t>>>, String> {
    let query = TESTS.as_ref().map_err(|e| e.clone())?;
    let mut found = Vec::new();
    let at = places(root, "class", source);
    definitions(root, "class_definition", &at, &mut found);
    Ok(found
        .into_iter()
        .flat_map(|class| matches_at(query, class, source))
        .collect())
}

#[cfg(test)]
mod tests {
    /// Honest edits to a `conftest.py` (ADR 0060), and the ones next to them that hide a test.
    #[test]
    fn a_conftest_edit_that_cannot_skip_more() {
        let harmless = |name: &str, old: &[&str], new: &[&str]| {
            let owned = |side: &[&str]| side.iter().map(|t| t.to_string()).collect::<Vec<_>>();
            super::harmless_hook(name, &owned(old), &owned(new), "")
        };
        let (list, more) = (
            "collect_ignore = [\"a.py\"]",
            "collect_ignore += [\"b.py\"]",
        );
        assert!(harmless("collect_ignore", &[list, more], &[list]));
        assert!(harmless("collect_ignore", &[list, more], &[]));
        assert!(!harmless("collect_ignore", &[list, more], &[more]));
        assert!(!harmless("collect_ignore", &[list], &[list, more]));
        assert!(!harmless("collect_ignore", &[more], &[list]));

        let helper = "def need(tool):\n    path = find(tool)\n    log(path)\n    if path is None:\n        pytest.skip(\"no tool\")\n    return path\n";
        assert!(harmless("need", &[helper], &[]));
        // A fixture of the same name in a folder above takes over, and may skip.
        let fixture = format!("@pytest.fixture\n{helper}");
        assert!(!harmless("need", &[&fixture], &[]));
        for (old, new, want) in [
            ("log(path)", "print(path)", false),
            ("return path", "return str(path)", true),
            ("path is None", "True", false),
            ("find(tool)", "None", false),
            ("log(path)", "path = None", false),
            ("log(path)", "pytest.skip(\"x\")", false),
            ("log(path)", "if tool:\n        return tool", false),
            ("need(tool)", "need(tool, path=exit())", false),
        ] {
            assert!(helper.contains(old), "{old}");
            let new = helper.replace(old, new);
            assert_eq!(harmless("need", &[helper], &[&new]), want, "{new}");
        }

        // What a new call after the skip leads to (ADR 0073).
        let start = "def start(tool):\n    return tool\n";
        let stop = "def start(tool):\n    pytest.skip(tool)\n";
        for (new, module, want) in [
            ("start(path)", start, true),
            ("start(path)", stop, false),
            ("start(path)", "from ci import start\n", false),
            (
                "start(path)",
                &format!("{start}start = pytest.skip\n"),
                false,
            ),
            (
                "start(path)",
                &format!("{start}from ci import (\n    start,\n)\n"),
                false,
            ),
            ("start(path)", &format!("{start}{stop}"), false),
            (
                "start(path)",
                "def start(tool):\n    return Host(tool)\n",
                true,
            ),
            (
                "start(path)",
                "def start(tool):\n    return stop(tool)\n",
                false,
            ),
            (
                "start(path)",
                "def start(tool):\n    return start(tool)\n",
                false,
            ),
            ("Stop(path)", "Stop = pytest.skip\n", false),
            ("Stop(path)", "Stop: object = pytest.skip\n", false),
            ("Stop(path)", "N, Stop = 1, pytest.skip\n", false),
            ("Stop(path)", "from pytest import skip as Stop\n", false),
            ("Stop(path)", "def Stop(tool):\n    bail(tool)\n", false),
            ("Stop(path)", "class Stop:\n    pass\n", true),
            ("open(path)", "open = pytest.skip\n", false),
            ("open(path)", "from pytest import skip as open\n", false),
            ("time.sleep(1)", "import fake as time\n", false),
            ("time.sleep(1)", "import time\n", true),
            ("start(path)", &format!("@guard\n{start}"), false),
            ("open(path).read()", start, true),
            ("ci.start(path)", start, false),
            ("request.getfixturevalue(path)", start, false),
            ("\"{}@{}\".format(tool, path)", start, true),
        ] {
            let new = helper.replace("return path", &format!("return {new}"));
            assert_eq!(
                super::harmless_hook(
                    "need",
                    &[helper.to_string()],
                    std::slice::from_ref(&new),
                    module
                ),
                want,
                "{new}{module}"
            );
        }
        for (made, call, want) in [
            ("key = folder(\"a\")", "key.write(tool)", false),
            ("key = open(\"a\")", "key.write(tool)", true),
            ("key = open(\"a\")", "key.skip(tool)", false),
            ("key = pytest", "key.fail(tool)", false),
            ("key = (pytest)", "key.fail(tool)", false),
            ("key = [tool]", "key.append(path)", true),
            ("key = [tool]\n    key += [path]", "key.append(path)", true),
            ("key += [path]", "key.append(path)", false),
            ("key = [ci][0]", "key.append(path)", false),
            ("key = len(tool) and ci", "key.append(path)", false),
            ("key = open(\"a\")\n    key = ci", "key.append(path)", false),
            ("key = str(tool)", "key.add_marker(tool)", false),
            ("key = str(tool)", "key.getfixturevalue(tool)", false),
            ("@ci", "key.append(path)", false),
        ] {
            let new = helper.replace(
                "return path",
                &format!("{made}\n    {call}\n    return path"),
            );
            assert_eq!(harmless("need", &[helper], &[&new]), want, "{new}");
        }

        let helper = "def need(tools):\n    ok = True\n    missing = []\n    if which(\"docker\") is None:\n        ok = False\n    for t in tools:\n        missing.append(t)\n    if missing or not ok:\n        pytest.skip(\"x\")\n    assert tools\n    log(tools)\n    return tools\n";
        for (old, new, want) in [
            ("return tools", "return str(tools)", true),
            ("which(\"docker\") is None", "True", false),
            ("missing.append(t)", "missing.append(1)", false),
            ("in tools", "in [1]", false),
            ("return tools", "return need_ci()", false),
            ("return tools", "return HELPERS[\"ci\"](tools)", false),
            ("log(tools)", "exec(tools)", false),
            ("log(tools)", "os.environ.pop(\"CI\")", false),
            ("    assert tools\n", "", false),
        ] {
            assert!(helper.contains(old), "{old}");
            let new = helper.replace(old, new);
            assert_eq!(harmless("need", &[helper], &[&new]), want, "{new}");
        }

        let hook = "def pytest_configure(config):\n    settings.configure(DEBUG=False, KEY=key())\n    django.setup()\n";
        for (old, new, want) in [
            ("False", "True, APPS=[\"a\", \"b\"]", true),
            ("False", "config.args.clear()", false),
            ("False", "(config := None)", false),
            ("DEBUG=False", "**options", false),
            ("False", "False, SILENCED_SYSTEM_CHECKS=[\"a\"]", false),
            ("django.setup()", "django.setup(1)", false),
        ] {
            assert!(hook.contains(old), "{old}");
            let new = hook.replace(old, new);
            assert_eq!(
                harmless("pytest_configure", &[hook], &[&new]),
                want,
                "{new}"
            );
        }
    }

    /// Two ways to say one thing (ADR 0061), and look-alikes that say another.
    #[test]
    fn a_hook_in_other_words() {
        let nested = "def pytest_runtest_setup(item):\n    if A:\n        run()\n    elif B and C:\n        # Why.\n        if D or E:\n            pytest.skip(\"x\")\n";
        let flat = "def pytest_runtest_setup(item):\n    if A:\n        run()\n    elif (\n        B\n        and C  # c\n        and (D or E)\n    ):\n        pytest.skip(\"x\")\n";
        assert!(super::same_code(nested, flat));
        for (old, new) in [
            ("and (D or E)", "and D or E"),
            ("and (D or E)", "or (D or E)"),
            ("and C  # c\n", ""),
            ("        B\n        and C", "        C\n        and B"),
            ("elif (", "if ("),
        ] {
            assert!(flat.contains(old), "{old}");
            assert!(!super::same_code(nested, &flat.replace(old, new)), "{new}");
        }
        // The `else` runs for another reason.
        for tail in ["    else:\n        run()\n", "    elif F:\n        run()\n"] {
            let (a, b) = (format!("{nested}{tail}"), format!("{flat}{tail}"));
            assert!(!super::same_code(&a, &b), "{tail}");
        }
        let inner = nested.replace(
            "skip(\"x\")\n",
            "skip(\"x\")\n        else:\n            run()\n",
        );
        let outer = format!("{flat}    else:\n        run()\n");
        assert!(!super::same_code(&inner, &outer));
        let more = format!("{nested}        run()\n");
        assert!(!super::same_code(&more, &format!("{flat}        run()\n")));

        let hook = |head: &str, body: &str| format!("{head}\n    return {body}\n");
        let old = "def pytest_report_collectionfinish(config, startdir, items):";
        for (new, body, want) in [
            (
                "def pytest_report_collectionfinish(config, start_path: Path, items):",
                "[1]",
                true,
            ),
            ("def pytest_report_collectionfinish(config):", "[1]", true),
            (
                "def pytest_report_collectionfinish(start_path: items.clear()):",
                "[1]",
                false,
            ),
            (
                "def pytest_report_collectionfinish(config, items=x()):",
                "[1]",
                false,
            ),
            (
                "def pytest_report_collectionfinish(config, items):",
                "startdir",
                false,
            ),
            (
                "def pytest_report_collectionfinish(config, items):",
                "locals()",
                false,
            ),
            (
                "def pytest_report_collectionfinish(config, items):",
                "f\"{startdir}\"",
                false,
            ),
            (
                "async def pytest_report_collectionfinish(config, items):",
                "[1]",
                false,
            ),
        ] {
            let same = super::same_code(&hook(old, body), &hook(new, body));
            assert_eq!(same, want, "{new} {body}");
        }
        // Without `self`, `item` is the plugin.
        assert!(!super::same_code(
            "def pytest_runtest_setup(self, item):\n    check(item)\n",
            "def pytest_runtest_setup(item):\n    check(item)\n"
        ));
        assert!(!super::same_code(
            "def pytest_need(item, strict):\n    return strict\n",
            "def pytest_need(strict, item):\n    return strict\n"
        ));
        // Not a hook, so its callers pass arguments by place.
        assert!(!super::same_code(
            "def need(a, b):\n    return a\n",
            "def need(a):\n    return a\n"
        ));

        let mark = "@pytest.mark.tryfirst\ndef pytest_addhooks(manager):\n    add(manager)\n";
        let same = |new: &str| super::same_code(mark, &mark.replace("pytest.mark.tryfirst", new));
        assert!(same("pytest.hookimpl(tryfirst=True)"));
        assert!(!same("pytest.hookimpl(trylast=True)"));
        assert!(!same("pytest.hookimpl(tryfirst=False)"));
        assert!(!same("pytest.mark.skip"));
        // The outer `hookimpl` would replace the inner one, and the wrapper never runs.
        let wrapper = |outer: &str, inner: &str| {
            format!("@pytest.{outer}\n@pytest.{inner}\ndef pytest_runtest_call(item):\n    yield\n")
        };
        let (first, wraps) = ("hookimpl(tryfirst=True)", "hookimpl(hookwrapper=True)");
        for inner in ["mark.hookwrapper", wraps] {
            let old = wrapper("mark.tryfirst", inner);
            assert!(!super::same_code(&old, &wrapper(first, wraps)), "{inner}");
        }

        let hint = |new: &str| {
            super::same_code(
                "def f() -> A:\n    pass\n",
                &format!("def f() -> {new}:\n    pass\n"),
            )
        };
        assert!(hint("(\n    A\n    | B[C]\n)"));
        assert!(!hint("A(B)"));
        assert!(!hint("A[B] (C)"));
        assert!(!hint("(A | B)(C)"));
    }

    #[test]
    fn a_hook_with_the_same_code() {
        let hook = "def pytest_runtest_setup(item):\n    if OLD:\n        pytest.skip(\"needs 3.4\")\n    pick(\"slow\")\n";
        let same = |old: &str, new: &str| {
            assert!(hook.contains(old), "{old}");
            super::same_code(hook, &hook.replace(old, new))
        };
        for (old, new) in [
            ("needs 3.4", "needs 3.14"),
            ("(item):", "(item: pytest.Item) -> dict[str, \"X\"] | None:"),
            (
                "    if OLD",
                "    \"\"\"Why.\"\"\"\n    # A note.\n    if OLD",
            ),
        ] {
            assert!(same(old, new), "{new}");
        }
        for (old, new) in [
            ("OLD", "True"),
            // The name says which test goes.
            ("\"slow\"", "\"pay\""),
            ("\"needs 3.4\"", "\"needs 3.4\", allow_module_level=True"),
            ("\"needs 3.4\"", "f\"{items.clear()}\""),
            (
                "    if OLD",
                "    f\"{item.session.items.clear()}\"\n    if OLD",
            ),
            ("(item):", "(item: items.clear()):"),
            ("(item):", "(item=None):"),
            ("(item):", "(item) -> exec('x'):"),
            ("    pick", "        pick"),
            (
                "    if OLD",
                "    # A note.\r    item.session.items.clear()\n    if OLD",
            ),
            ("    if OLD", "    # A note.\u{c}\n    if OLD"),
        ] {
            assert!(!same(old, new), "{new}");
        }
    }

    #[test]
    fn a_file_python_reads_otherwise_is_an_error() {
        for text in [
            "# coding: utf-7\nx = 1\n",
            "#!/bin/python\n# -*- coding=UTF_7 -*-\nx = 1\n",
            "# coding of coding: utf-7\nx = 1\n",
            "# note\rx = 1\n",
            "# coding: gbk\nx = \"\u{4f60}\\\"\n",
            "# coding: shift_jis_2004\nx = 1\n",
        ] {
            assert!(super::parse(text).is_err(), "{text:?}");
        }
        for text in [
            "# -*- coding: utf-8 -*-\r\nx = 1\r\n",
            "# vim: set fileencoding=latin_1 :\nx = 1\n",
            "# a note on coding\nx = 1\n",
            "# -*- coding: gbk -*-\nx = 1\n",
            "# coding: koi8-r\nx = 1\n",
        ] {
            assert!(super::parse(text).is_ok(), "{text:?}");
        }
    }

    /// How many skips a test gets from calling `need` in a module with these first lines.
    fn skips_of_need(top: &str, exit: &str) -> usize {
        let source = format!("{top}\n\ndef need(x):\n    if x:\n        {exit}\n    return x\n");
        let tree = super::parse(&source).unwrap();
        let [calls, _] = super::exported_skips(tree.root_node(), &source).unwrap();
        calls.get("need").copied().unwrap_or(0)
    }

    #[test]
    fn only_an_exit_that_fails_is_no_skip() {
        for top in [
            "import sys",
            "import os\nimport sys\n\nARGS = sys.argv",
            "import os, sys",
            "from sys import argv, exit",
            "from sys import exit",
        ] {
            assert_eq!(skips_of_need(top, "exit(1)"), 0, "{top}");
        }
        assert_eq!(skips_of_need("import sys", "sys.exit(\"no such file\")"), 0);
        for exit in [
            "sys.exit()",
            "sys.exit(0)",
            "sys.exit(x)",
            "sys.exit(256)",
            "exit(\"done\", returncode=0)",
            "os._exit(1)",
            "pytest.exit(\"x\")",
        ] {
            assert_eq!(skips_of_need("import sys, os, pytest", exit), 1, "{exit}");
        }
        for top in [
            "from pytest import (\n    exit,\n)",
            "from pytest import skip as exit",
            "from ci import *",
            "(exit := skip)",
            "exit: object = skip",
            "exit, y = skip, 1",
            "exit = skip",
            "def exit(n):\n    pytest.skip()",
        ] {
            assert_eq!(skips_of_need(top, "exit(\"done\")"), 1, "{top}");
        }
        for top in [
            "import fake as sys",
            "from ci import (\n    sys,\n)",
            "import ci.sys as sys",
            "from .sys import exit",
            "import sys\nsys.exit = skip",
            "import sys\nsetattr(sys, \"exit\", skip)",
        ] {
            assert_eq!(skips_of_need(top, "sys.exit(1)"), 1, "{top}");
        }
    }

    #[test]
    fn skip_words_cover_the_queries() {
        // The names in a query stand in `"^(skip|xfail)$"` patterns and `"skipTest"` strings.
        for query in [super::PY_SKIPS, super::PY_RAISES, super::PY_MARKS] {
            let code = query.lines().filter(|l| !l.trim_start().starts_with(';'));
            for line in code.filter(|l| l.contains("#match?") || l.contains("#eq?")) {
                let object = ["@module", "@key", "@empty"];
                if object.iter().any(|o| line.contains(o)) {
                    continue;
                }
                let names = line
                    .split('"')
                    .nth(1)
                    .unwrap()
                    .replace("_?exit", "exit|_exit");
                for name in names
                    .split(['^', '$', '(', ')', '|'])
                    .filter(|n| !n.is_empty())
                {
                    assert!(
                        super::SKIP_WORDS.contains(&name),
                        "{name} is in no SKIP_WORDS"
                    );
                }
            }
        }
    }

    #[test]
    fn what_a_text_search_leaves_out_holds_nothing() {
        // Each check that reads the text first must agree with a search of the whole tree.
        let source = "class A(B):\n    class C(D.TestCase): pass\n    async def f(self):\n        \
                      if x:\n            def g(): return 1\n            return\n\
                      @pytest.mark.skipif(\n  True)\ndef test_a(x=lambda: 0):\n    \
                      if \\\n  False:\n        assert x\n    if None: skip()\n    if 0x0: assert y\n\
                      if a:\n    class E(A): x = 'def class return'\n";
        let tree = super::parse(source).unwrap();
        let root = tree.root_node();
        let query = |q: &'static super::LazyLock<Result<super::Query, String>>, name: &str| {
            let found = super::matches(q.as_ref().unwrap(), root, source);
            let mut at: Vec<_> = found
                .iter()
                .filter_map(|m| Some(m.get(name)?.byte_range()))
                .map(|r| (r.start, r.end))
                .collect();
            at.sort();
            at
        };
        let mut defs = Vec::new();
        super::functions(root, source, &mut defs);
        let bodies = defs.iter().map(|d| d.child_by_field_name("body").unwrap());
        let mut bodies: Vec<_> = bodies.map(|b| (b.start_byte(), b.end_byte())).collect();
        bodies.sort();
        assert_eq!(bodies.len(), 3);
        assert_eq!(bodies, query(&super::TESTS, "body"));
        for name in ["class", "class_node", "any_class", "any_base"] {
            let found = super::class_matches(root, source).unwrap();
            let found = found.iter().filter_map(|m| Some(m.get(name)?.byte_range()));
            let mut found: Vec<_> = found.map(|r| (r.start, r.end)).collect();
            found.sort();
            assert_eq!(found, query(&super::TESTS, name), "{name}");
        }
        // One of these alone, so another one's words can't answer for it.
        for skip in [
            "raise Skipped('x')",
            "raise outcomes.Skipped",
            "raise pytest.skip.Exception('x')",
            "raise pytest.xfail.Exception",
            "raise unittest.SkipTest",
            "raise SystemExit",
            "self.skipTest('x')",
            "pytest.importorskip('x')",
        ] {
            let tree = super::parse(skip).unwrap();
            let skips = super::SKIPS.as_ref().unwrap();
            assert_eq!(
                super::skip_calls(skips, tree.root_node(), skip),
                1,
                "{skip}"
            );
        }
        let test_a = defs.last().unwrap().child_by_field_name("body").unwrap();
        assert_eq!(super::returns(test_a, source), 0);
        let f = defs[0].child_by_field_name("body").unwrap();
        assert_eq!(super::returns(f, source), 1);
    }

    #[test]
    fn only_a_change_an_importer_can_see_matters() {
        let base = "from a import Base, other\nimport pytest\n\
                    class T(Base):\n    def x(self, skipna): return 1\n\
                    def needs_db(): pytest.skip()\ndef assert_ok(x): assert x\n";
        let same = |old: &str, new: &str| {
            let new = super::module(&base.replace(old, new));
            super::module(base).same_for_importers(&new)
        };
        assert!(same("return 1", "return 2"));
        assert!(same(", other", ""));
        // A class is no longer a test class, by its base, its own import or its constructor.
        assert!(!same("T(Base)", "T"));
        assert!(!same("from a", "from b"));
        assert!(!same("def x", "def __init__"));
        // A skip is added, a skip helper renamed, an assertion function emptied.
        assert!(!same(
            "def assert_ok",
            "needs_x = pytest.mark.skip\ndef assert_ok"
        ));
        assert!(!same("needs_db", "needs_it"));
        assert!(!same("def assert_ok", "pytest.skip()\ndef assert_ok"));
        assert!(!same("assert x\n", "pass\n"));
        // It can't be read.
        assert!(!same("return 1", "return ("));
    }

    #[test]
    fn mentioned_imports_finds_every_from_import() {
        let source = "from a.b import c\nfrom .d import(e)\nfrom . f \\\n import *\nfrom g import*\n\
                      if x:\n    from .importer import h\n\
                      from .from_env import i\nfrom .load_from_db import j\nfrom .data_from import k\n\
                      from l.fromage import m\nfrom from_n import o\nfrom.p import q;from .r import*;x=1\n\
                      from .s import*#noqa\n# from here on, not an import\nfrom .t import u\n\
                      from .v import (  # (b, a)\n    w,\n    x as y,\n)\nfrom .z import a, \\\n    b as c\n";
        let found = super::mentioned_imports(source);
        let module = super::module(source);
        assert_eq!(module.imports().len(), 18);
        for import in module.imports() {
            let from = import.module.replace(' ', "");
            assert!(
                found.iter().any(|(m, _)| *m == from),
                "{from} not in {found:?}"
            );
            let there = module.may_come_from(&import.local);
            let there: Vec<_> = there.collect();
            assert!(there.contains(&(&from, &import.name)), "{from}: {there:?}");
        }
    }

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
        let tests = super::tests(
            source,
            &super::Names::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(tests[0].func.checks.len(), 8);
    }

    #[test]
    fn assertions_that_cannot_fail_do_not_count() {
        let source = "\
def test_x():
    assert True
    assert 1, 'msg'
    assert 0x1
    assert (x, 'msg')
    assert x == x
    assert not None
    assert x or True
    self.assertTrue([1])
    self.assertFalse(0)
    self.assertEqual(a.b, a.b)
    assert \\
        True
    self.assertEqual( \\
        a, a)
    np.testing.assert_array_equal(a, a)
    assert x
    assert ''
    assert x != x
    assert f() == f()
    assert x and True
    self.assertNotEqual(a, a)
    self.assertEqual(a, b)
";
        let tests = super::tests(
            source,
            &super::Names::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(
            tests[0].func.checks,
            [
                "x",
                "''",
                "x != x",
                "f() == f()",
                "x and True",
                "a != a",
                "a == b"
            ]
        );
    }

    /// Its functions are read as helpers first, and that is reused where it can't matter.
    #[test]
    fn a_test_is_not_read_as_a_helper() {
        let checks = |source: &str| -> Vec<(String, Vec<String>, bool)> {
            let none = Default::default();
            let names = super::Names::default();
            let tests = super::tests(
                source,
                &names,
                &none,
                &Default::default(),
                &Default::default(),
                &Default::default(),
            );
            let tests = tests.unwrap().into_iter();
            tests
                .map(|t| {
                    (
                        t.func.text.to_string(),
                        t.func.checks,
                        t.func.late.is_some(),
                    )
                })
                .collect()
        };
        // Reused, but without the decorator that belongs to a helper's text.
        let plain = "def test_a():\n    assert a";
        let marked = format!("@pytest.mark.slow\n{plain}\n");
        assert_eq!(checks(&marked), [(plain.into(), vec!["a".into()], false)]);
        // What follows a `return` is dead in a helper, and what follows a `yield` runs late.
        let source = "def test_a():\n    assert a\n    return\n    assert b\n";
        assert_eq!(checks(source)[0].1, ["a", "b"]);
        let source = "def test_a():\n    assert a\n    yield\n    assert b\n";
        assert!(!checks(source)[0].2);
        // A helper's hollow assertions are settled where it's called, a test's here.
        let source = "def assert_ok(x):\n    pass\ndef test_a():\n    assert_ok(a)\n    assert b\n";
        assert_eq!(checks(source)[0].1, ["b"]);
        // Of two classes with one name, pytest runs the last.
        let class = |x| format!("class TestA:\n    def test_a(self):\n        assert {x}\n");
        assert_eq!(checks(&(class("a") + &class("b")))[0].1, ["b"]);
    }

    #[test]
    fn hollow_assertion_functions() {
        let source = "\
def assert_ok(x):
    pass
def assert_loop(x):
    assert_ok(x)
    assert True
def assert_raises_on_bad(x):
    if not x:
        raise AssertionError(x)
def assert_wraps(x):
    assert_raises_on_bad(x)
def assert_lib(x):
    np.testing.assert_allclose(x, 1)
def assert_validated(x):
    validate(x)
def assert_vacuous_call(self):
    self.assertTrue(1)
class T:
    def assertNothing(self, x):
        '''Docstring only.'''
    def test_route(self):
        def fail():
            pass
";
        let mut hollow: Vec<String> = super::Module::read(source)
            .unwrap()
            .hollow
            .into_iter()
            .collect();
        hollow.sort();
        assert_eq!(
            hollow,
            [
                ".assertNothing",
                "assert_loop",
                "assert_ok",
                "assert_vacuous_call"
            ]
        );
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
        let tests = super::tests(
            source,
            &super::Names::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
        )
        .unwrap();
        assert_eq!(tests[0].skips, 0);
        assert_eq!(tests[1].skips, 6);
    }

    #[test]
    fn setup_calls_named_fail_are_not_assertions() {
        let source = "def test_x():\n    failover()\n    fail_count()\n    failing_card()\n    self.failUnlessEqual(a, b)\n";
        assert_eq!(
            super::tests(
                source,
                &super::Names::default(),
                &Default::default(),
                &Default::default(),
                &Default::default(),
                &Default::default()
            )
            .unwrap()[0]
                .func
                .checks
                .len(),
            1
        );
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
        let names: Vec<String> = super::tests(
            source,
            &super::Names::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
        )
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
        assert!(
            super::tests(
                "def test_a(:\n",
                &super::Names::default(),
                &Default::default(),
                &Default::default(),
                &Default::default(),
                &Default::default()
            )
            .is_err()
        );
        let pytest = super::Names::default();
        assert!(pytest.is_test_file("pkg/test_pay.py"));
        assert!(pytest.is_test_file("pay_test.py"));
        assert!(!pytest.is_test_file("pkg/pay.py"));
        assert!(!pytest.is_test_file("test_pay.rb"));
    }

    #[test]
    fn a_projects_own_pytest_names_are_read() {
        let mut pytest = super::Names::default();
        pytest
            .add_config(
                "setup.cfg",
                "[metadata]\npython_files = nope_*.py\n[tool:pytest] # c\npython_files = check_*.py\n    \
                 pay/*_spec.py\npython_functions = check_ *_works\n; c\npython_classes = Spec\n",
            )
            .unwrap();
        pytest
            .add_config(
                "pyproject.toml",
                "[tool.pytest.ini_options]\npython_files = [\"t[!x]_*.py\"]\n",
            )
            .unwrap();
        pytest
            .add_config("pytest.ini", "[pytest]\npython_classes: Suite?\n")
            .unwrap();
        assert!(pytest.add_config("pyproject.toml", "[tool").is_err());
        for (path, want) in [
            ("a/check_pay.py", true),
            ("pay/x_spec.py", true),
            ("a/pay/x_spec.py", true),
            ("x_spec.py", false),
            ("nope_a.py", false),
            ("ta_x.py", true),
            ("tx_x.py", false),
            ("test_a.py", true),
            ("check_pay.txt", false),
        ] {
            assert_eq!(pytest.is_test_file(path), want, "{path}");
        }
        let source = "def check_a():\n    assert 1\ndef it_works():\n    assert 1\n\
                      def helper():\n    pass\nclass SpecPay:\n    def check_b(self):\n        pass\n\
                      class SuiteA:\n    def test_c(self):\n        pass\n\
                      class Other:\n    def check_d(self):\n        pass\n";
        let names: Vec<String> = super::tests(
            source,
            &pytest,
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
        )
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
        assert_eq!(
            names,
            ["check_a", "it_works", "SpecPay::check_b", "SuiteA::test_c"]
        );
    }

    #[test]
    fn glob_works_like_fnmatch() {
        for (pattern, text, want) in [
            ("*", "", true),
            ("a*b", "a/x/b", true),
            ("a?c", "abc", true),
            ("a?c", "ac", false),
            ("[]a]", "]", true),
            ("[a-c]x", "bx", true),
            ("[!a-c]x", "bx", false),
            ("[a", "[a", true),
        ] {
            assert_eq!(super::glob(pattern, text), want, "{pattern} {text}");
        }
    }
}
