//! Parses Go test files with tree-sitter. Pure: text in, tests out.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use tree_sitter::{Node, Parser, Query, QueryCursor, StreamingIterator};

/// What a Go test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const GO_TESTS: &str = include_str!("../queries/go/tests.scm");
/// The names a file gives test handles, testify packages and suites.
const GO_NAMES: &str = include_str!("../queries/go/names.scm");
/// What counts as an assertion inside a Go test.
const GO_ASSERTIONS: &str = include_str!("../queries/go/assertions.scm");
/// What counts as skipping a Go test or cutting it short.
const GO_SKIPS: &str = include_str!("../queries/go/skips.scm");
const GO_QUIET_RETURNS: &str = include_str!("../queries/go/quiet_returns.scm");
/// Calls to functions by plain name, to follow skip helpers.
const GO_CALLS: &str = include_str!("../queries/go/calls.scm");
/// What TestMain does before running the tests.
const GO_MAIN: &str = include_str!("../queries/go/main.scm");

/// What one Go file holds, as far as the rules care.
#[derive(Clone)]
pub struct GoFile {
    /// The name in its `package` clause.
    pub package: String,
    /// Its imports: (the name it's given, if any, like `tu` in `tu "x/testutil"`; the path).
    pub imports: Vec<(Option<String>, String)>,
    pub tests: Vec<TestFn>,
    /// Funcs and methods that make a skip call themselves, each with whether that skip runs
    /// every time the func does (not behind an `if`, loop or switch in it).
    pub skippers: Vec<(String, bool)>,
    /// Every helper call in a func or method: (the one it sits in, the one it calls, whether
    /// the call runs every time).
    pub calls: Vec<(String, Callee, bool)>,
    /// Struct types that embed testify's `suite.Suite`.
    pub suites: Vec<String>,
}

/// A func a helper call reaches: `needsDB(t)` or `s.needsDB()` in the same package
/// (`package` is None), or `testutil.NeedsDocker(t)` through an import (`package` is the
/// name before the dot).
#[derive(Clone)]
pub struct Callee {
    pub package: Option<String>,
    pub name: String,
}

/// One test function found in a file.
#[derive(Clone)]
pub struct TestFn {
    /// `TestRefund`, or `RefundSuite.TestRefund` for a suite method.
    pub name: String,
    /// For a suite method, its receiver type; kept only if that type is a suite.
    pub suite: Option<String>,
    /// The source text of the body, `{ ... }`, used to spot a pure rename.
    pub body: String,
    /// How many assertion calls the body makes, subtests included.
    pub assertions: usize,
    /// Skip calls and early returns in the body, subtests included.
    pub skips: usize,
    /// Bare `return`s ending a branch that doesn't assert, and `goto`s, at any depth: a
    /// warning's count (ADR 0023).
    pub quiet_returns: usize,
    /// How many of those aren't behind an `if`, loop or switch.
    pub hard_skips: usize,
    /// Helper calls: (callee, not behind a condition, named like a skip). Whether a callee
    /// skips depends on other files and packages, so the caller decides.
    pub helper_calls: Vec<(Callee, bool, bool)>,
    /// For TestMain: whether it gets to `m.Run()` (calls it, with no return or `os.Exit(0)`
    /// before). True for every other test.
    pub reaches_run: bool,
}

/// Every query, compiled once per run: compiling is most of the time a check takes.
struct Queries {
    /// tests.scm, names.scm, skips.scm and calls.scm as one query, so a file is walked once
    /// for all four: the walk, not the matching, is most of a query's time (ADR 0031).
    file: Query,
    /// Which of `FILE_PARTS` each pattern of `file` is from.
    part_of: Vec<usize>,
    assertions: Query,
    quiet_returns: Query,
    main: Query,
}

/// The parts of `Queries::file`, in order.
const FILE_PARTS: [&str; 4] = [GO_TESTS, GO_NAMES, GO_SKIPS, GO_CALLS];

static QUERIES: LazyLock<Result<Queries, String>> = LazyLock::new(|| {
    let language = tree_sitter_go::LANGUAGE.into();
    let query = |text: &str| Query::new(&language, text).map_err(|e| e.to_string());
    // Where each part starts in the joined text; a pattern belongs to the last part starting
    // at or before it.
    let mut starts = Vec::new();
    let mut joined = String::new();
    for part in FILE_PARTS {
        starts.push(joined.len());
        joined += part;
        joined += "\n";
    }
    let file = query(&joined)?;
    let part_of = (0..file.pattern_count())
        .map(|i| {
            let start = file.start_byte_for_pattern(i);
            starts.iter().rposition(|&s| s <= start).unwrap_or(0)
        })
        .collect();
    Ok(Queries {
        file,
        part_of,
        assertions: query(GO_ASSERTIONS)?,
        quiet_returns: query(GO_QUIET_RETURNS)?,
        main: query(GO_MAIN)?,
    })
});

/// The names one file uses for test handles, testify and suite receivers.
struct Names {
    handles: HashSet<String>,
    testify: HashSet<String>,
    suites: HashSet<String>,
    /// Whether testify is dot-imported, so bare `Equal(t, ...)` calls are assertions.
    dot_testify: bool,
}

/// Parses one Go test file.
/// Any syntax error is an `Err`: testguard does not guess about code it can't read (ADR 0001).
/// Compiles the queries now rather than on first use.
pub fn prepare() {
    LazyLock::force(&QUERIES);
}

/// Whether `node` sits in a closure that runs after the test's own code: one handed to
/// `Cleanup` or deferred. A return there can't stop the test's assertions.
fn runs_after_test(mut node: Node, source: &str) -> bool {
    while let Some(parent) = node.parent() {
        if node.kind() == "func_literal" {
            let deferred = parent.kind() == "call_expression"
                && parent
                    .parent()
                    .is_some_and(|p| p.kind() == "defer_statement");
            let cleanup = parent.kind() == "argument_list"
                && parent
                    .parent()
                    .and_then(|call| call.child_by_field_name("function"))
                    .and_then(|f| f.child_by_field_name("field"))
                    .is_some_and(|field| &source[field.byte_range()] == "Cleanup");
            if deferred || cleanup {
                return true;
            }
        }
        node = parent;
    }
    false
}

/// Only a test file's tests are listed (`tests`); other files are read for their helpers.
pub fn go_file(source: &str, tests: bool) -> Result<GoFile, String> {
    let language = tree_sitter_go::LANGUAGE.into();
    let mut parser = Parser::new();
    parser.set_language(&language).map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("the parser gave up")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("it has a syntax error".to_string());
    }

    let q = QUERIES.as_ref().map_err(|e| e.clone())?;
    let text = |node: Node| source[node.byte_range()].to_string();

    // Two walks over the tree: the joined query and `Places`. A big file would hold up the
    // whole run on one core, so its two run at once (ADR 0030); a small one isn't worth a thread.
    let walk_query = || {
        let mut parts: [Vec<_>; 4] = Default::default();
        for (pattern, found) in matches_with_pattern(&q.file, root, source) {
            parts[q.part_of[pattern]].push(found);
        }
        parts
    };
    let walk_places = || Places::new(root, source);
    let (parts, places) = if source.len() < 32 * 1024 {
        (walk_query(), walk_places())
    } else {
        std::thread::scope(|s| {
            let places = s.spawn(walk_places);
            let parts = walk_query();
            (parts, places.join().expect("a query thread panicked"))
        })
    };
    let [found_tests, found_names, found_skips, found_calls] = parts;
    // Only a test file's tests are listed.
    let found_tests = match tests {
        true => found_tests,
        false => Vec::new(),
    };
    let names = names(&found_names, source);
    let captured = |capture: &str| -> Vec<String> {
        found_names
            .iter()
            .filter_map(|m| m.get(capture).map(|n| text(*n)))
            .collect()
    };
    let mut file = GoFile {
        package: captured("package").into_iter().next().unwrap_or_default(),
        imports: found_names
            .iter()
            .filter_map(|m| {
                let path = text(*m.get("import_path")?);
                Some((
                    m.get("import_name").map(|n| text(*n)),
                    path.trim_matches('"').to_string(),
                ))
            })
            .collect(),
        tests: Vec::new(),
        skippers: Vec::new(),
        calls: Vec::new(),
        suites: captured("suite_type"),
    };

    // Skips anywhere in the file, as node ids, so a call matched two ways counts once.
    let skip_matches: Vec<_> = found_skips
        .into_iter()
        .filter(|m| names.real(m, source))
        .collect();
    for node in skip_matches.iter().filter_map(|m| m.get("skip")) {
        if let Some(func) = places.function(*node) {
            file.skippers.push((func, places.unconditional(*node)));
        }
    }
    let skip_nodes: HashMap<usize, Node> = skip_matches
        .iter()
        .flat_map(|m| {
            let forward_goto = m.get("goto").filter(|g| {
                places.unconditional(**g)
                    && m.get("label").is_some_and(|l| jumps_forward(*l, source))
            });
            m.get("skip").or(m.get("return")).or(forward_goto)
        })
        .map(|n| (n.id(), *n))
        .collect();
    // Calls to helpers named like a skip (`skipOnCI(t)`). They count as skips through
    // `helper_calls`, so that a helper testguard can read is judged by what it does.
    let named_helpers: HashSet<usize> = skip_matches
        .iter()
        .filter(|m| m.contains_key("helper"))
        .filter_map(|m| m.get("skip").map(|n| n.id()))
        .collect();
    // Helper calls, as (call, what it calls). A method on a suite receiver stays in the package.
    let calls: Vec<(Node, Callee)> = found_calls
        .iter()
        .map(|m| {
            let package = m
                .get("qualifier")
                .map(|n| text(*n))
                .filter(|q| !names.suites.contains(q));
            (
                m["call"],
                Callee {
                    package,
                    name: text(m["name"]),
                },
            )
        })
        .collect();
    for (call, callee) in &calls {
        if let Some(func) = places.function(*call) {
            file.calls
                .push((func, callee.clone(), places.unconditional(*call)));
        }
    }

    for m in &found_tests {
        let (name, body) = (m["name"], m["body"]);
        let func = body.parent().unwrap_or(body);
        let inside =
            |n: &Node| body.start_byte() <= n.start_byte() && n.end_byte() <= body.end_byte();
        let skips: Vec<&Node> = skip_nodes
            .values()
            .filter(|n| inside(n) && !named_helpers.contains(&n.id()))
            .collect();
        let suite = m.get("suite").map(|n| text(*n));
        file.tests.push(TestFn {
            name: match &suite {
                Some(s) => format!("{s}.{}", text(name)),
                None => text(name),
            },
            suite,
            body: text(body),
            assertions: matches(&q.assertions, body, source)
                .iter()
                .filter(|m| names.real(m, source))
                .filter_map(|m| m.get("assertion").map(|n| n.id()))
                .collect::<HashSet<_>>()
                .len(),
            skips: skips.len(),
            quiet_returns: matches(&q.quiet_returns, body, source)
                .iter()
                .filter_map(|m| m.get("return"))
                .filter(|ret| ret.kind() == "goto_statement" || ret.named_child_count() == 0)
                .filter(|ret| !runs_after_test(**ret, source))
                .filter(|ret| {
                    // Every goto counts: its block's assertions may be the ones it jumps past.
                    if ret.kind() == "goto_statement" {
                        return true;
                    }
                    let block = ret.parent().and_then(|list| list.parent()).unwrap_or(**ret);
                    !matches(&q.assertions, block, source)
                        .iter()
                        .any(|m| m.contains_key("assertion") && names.real(m, source))
                })
                .map(|ret| ret.id())
                .collect::<HashSet<_>>()
                .len(),
            hard_skips: skips.iter().filter(|n| places.unconditional(***n)).count(),
            helper_calls: calls
                .iter()
                .filter(|(c, _)| {
                    inside(c)
                        && (!skip_nodes.contains_key(&c.id()) || named_helpers.contains(&c.id()))
                })
                .map(|(c, callee)| {
                    (
                        callee.clone(),
                        places.unconditional(*c),
                        named_helpers.contains(&c.id()),
                    )
                })
                .collect(),
            reaches_run: text(name) != "TestMain"
                || reaches_run(&matches(&q.main, body, source), func, source),
        });
    }
    Ok(file)
}

impl Names {
    /// Whether a match's @handle, @conversion, @testify and @suite captures (where it has
    /// them) name a real test handle, `testing`, testify package or object, and suite receiver.
    fn real(&self, m: &HashMap<String, Node>, source: &str) -> bool {
        let is = |capture: &str, set: &HashSet<String>| {
            m.get(capture)
                .is_none_or(|n| set.contains(&source[n.byte_range()]))
        };
        is("handle", &self.handles)
            && m.get("conversion")
                .is_none_or(|n| &source[n.byte_range()] == "testing")
            && is("testify", &self.testify)
            && is("suite", &self.suites)
            && (self.dot_testify || !m.contains_key("dotted"))
    }
}

/// Collects the names from names.scm matches.
fn names(found: &[HashMap<String, Node>], source: &str) -> Names {
    let text = |n: &Node| source[n.byte_range()].to_string();
    let set = |defaults: &[&str], capture: &str| -> HashSet<String> {
        let mut set: HashSet<String> = defaults.iter().map(|s| s.to_string()).collect();
        set.extend(found.iter().filter_map(|m| m.get(capture).map(text)));
        set
    };
    // The usual names stay in, so nothing seen before is lost.
    let mut handles = set(&["t", "b", "f", "tb"], "handle");
    for m in found {
        if let (Some(copy), Some(original)) = (m.get("copy"), m.get("original"))
            && handles.contains(&text(original))
        {
            handles.insert(text(copy));
        }
    }
    let mut testify = set(&["assert", "require"], "testify");
    for m in found {
        if let (Some(object), Some(maker)) = (m.get("object"), m.get("maker"))
            && testify.contains(&text(maker))
        {
            testify.insert(text(object));
        }
    }
    let suites = set(&[], "receiver");
    Names {
        handles,
        testify,
        suites,
        dot_testify: found.iter().any(|m| m.contains_key("dot_testify")),
    }
}

/// Every match of `query` under `node`, as its captures by name.
pub(crate) fn matches<'t>(
    query: &Query,
    node: Node<'t>,
    source: &str,
) -> Vec<HashMap<String, Node<'t>>> {
    matches_with_pattern(query, node, source)
        .into_iter()
        .map(|(_, found)| found)
        .collect()
}

/// `matches`, but only of the patterns that start at `node` itself, not further down.
pub(crate) fn matches_at<'t>(
    query: &Query,
    node: Node<'t>,
    source: &str,
) -> Vec<HashMap<String, Node<'t>>> {
    let mut cursor = QueryCursor::new();
    cursor.set_max_start_depth(Some(0));
    collect(query, cursor, node, source)
        .into_iter()
        .map(|(_, found)| found)
        .collect()
}

/// `matches`, each with the index of the pattern that matched.
fn matches_with_pattern<'t>(
    query: &Query,
    node: Node<'t>,
    source: &str,
) -> Vec<(usize, HashMap<String, Node<'t>>)> {
    collect(query, QueryCursor::new(), node, source)
}

fn collect<'t>(
    query: &Query,
    mut cursor: QueryCursor,
    node: Node<'t>,
    source: &str,
) -> Vec<(usize, HashMap<String, Node<'t>>)> {
    let mut found = cursor.matches(query, node, source.as_bytes());
    let mut all = Vec::new();
    while let Some(m) = found.next() {
        let names = query.capture_names();
        all.push((
            m.pattern_index,
            m.captures()
                .iter()
                .map(|c| (names[c.index as usize].to_string(), c.node))
                .collect(),
        ));
    }
    all
}

/// Where each call, selector and return in a file sits, by node id: the top-level func or
/// method around it, and whether it runs every time its func (or closure) runs, with no `if`,
/// loop, switch or select between them. Found in one walk down the tree, because tree-sitter
/// answers `parent()` by searching down from the root, which made climbing up from each node
/// a fifth of a run (ADR 0019).
/// shortcut: a func and a method with the same name count as one helper (a skip in either marks both, only ever adding findings), key methods by type if that shows up
struct Places {
    funcs: Vec<String>,
    by_node: HashMap<usize, (Option<usize>, bool)>,
}

impl Places {
    fn new(root: Node, source: &str) -> Places {
        let mut places = Places {
            funcs: Vec::new(),
            by_node: HashMap::new(),
        };
        let mut stack = vec![(root, None, true)];
        while let Some((node, func, always)) = stack.pop() {
            let (func, always) = match node.kind() {
                "function_declaration" | "method_declaration" => {
                    let name = node.child_by_field_name("name");
                    places
                        .funcs
                        .push(name.map_or(String::new(), |n| source[n.byte_range()].to_string()));
                    (name.map(|_| places.funcs.len() - 1), true)
                }
                "func_literal" => (func, true),
                // `if true { ... }` (or `if 1 == 1`): the body runs every time, and so does
                // the `else` of `if false`.
                "if_statement" if literal_if(node, source).is_some() => {
                    let taken = literal_if(node, source).unwrap_or(false);
                    for child in node.children(&mut node.walk()) {
                        let runs = if node.child_by_field_name("consequence") == Some(child) {
                            always && taken
                        } else if node.child_by_field_name("alternative") == Some(child) {
                            always && !taken
                        } else {
                            always
                        };
                        stack.push((child, func, runs));
                    }
                    continue;
                }
                "if_statement"
                | "for_statement"
                | "expression_switch_statement"
                | "type_switch_statement"
                | "select_statement" => (func, false),
                _ => (func, always),
            };
            if matches!(
                node.kind(),
                "call_expression" | "selector_expression" | "return_statement" | "goto_statement"
            ) {
                places.by_node.insert(node.id(), (func, always));
            }
            stack.extend(node.children(&mut node.walk()).map(|c| (c, func, always)));
        }
        places
    }

    /// The name of the top-level func or method a node sits in.
    fn function(&self, node: Node) -> Option<String> {
        let (func, _) = self.by_node.get(&node.id())?;
        Some(self.funcs[(*func)?].clone())
    }

    /// Whether a node runs every time its func (or closure) runs.
    fn unconditional(&self, node: Node) -> bool {
        self.by_node
            .get(&node.id())
            .is_none_or(|(_, always)| *always)
    }
}

/// Whether TestMain calls `m.Run()` on its own parameter (not where it can never run), with
/// no return or `os.Exit(0)` before it outside a closure.
fn reaches_run(found: &[HashMap<String, Node>], func: Node, source: &str) -> bool {
    let param = func
        .child_by_field_name("parameters")
        .and_then(|p| p.named_child(0))
        .and_then(|p| p.child_by_field_name("name"))
        .map(|n| &source[n.byte_range()]);
    let first_run = found
        .iter()
        .filter(|m| {
            m.get("receiver").map(|r| &source[r.byte_range()]) == param
                && m.get("args").is_some_and(|a| a.named_child_count() == 0)
        })
        .filter_map(|m| m.get("run"))
        .filter(|run| !never_runs(**run, source))
        .map(|run| run.start_byte())
        .min();
    let Some(first_run) = first_run else {
        return false;
    };
    !found
        .iter()
        .filter(|m| {
            m.get("code")
                .is_none_or(|c| matches!(constant(*c, source), Some(Constant::Int(n)) if n.rem_euclid(256) == 0))
        })
        .filter_map(|m| m.get("stop"))
        .any(|stop| stop.start_byte() < first_run && !in_closure(*stop))
}

/// Whether a goto's label comes after it in its func (labels are scoped to a func or closure).
fn jumps_forward(label: Node, source: &str) -> bool {
    let name = &source[label.byte_range()];
    let mut scope = label;
    while !matches!(
        scope.kind(),
        "function_declaration" | "method_declaration" | "func_literal"
    ) {
        let Some(parent) = scope.parent() else {
            return false;
        };
        scope = parent;
    }
    let mut todo = vec![scope];
    while let Some(node) = todo.pop() {
        if node.kind() == "labeled_statement"
            && node
                .child_by_field_name("label")
                .is_some_and(|l| &source[l.byte_range()] == name)
        {
            return node.start_byte() > label.start_byte();
        }
        todo.extend(node.children(&mut node.walk()));
    }
    false
}

/// Whether a node can never run: it sits under an `if` whose condition of literals is false
/// (`if false`, `if 1 == 2`), in the `else` of one that is true, or in a closure thrown away
/// with `_ = func() { ... }`.
/// shortcut: only these shapes, a condition that is never true at run time (`if os.Getenv("X") == "never"`) isn't seen, see brain/maps/blind-spots.md
fn never_runs(mut node: Node, source: &str) -> bool {
    while let Some(parent) = node.parent() {
        match parent.kind() {
            "if_statement"
                if (parent.child_by_field_name("consequence") == Some(node)
                    && literal_if(parent, source) == Some(false))
                    || (parent.child_by_field_name("alternative") == Some(node)
                        && literal_if(parent, source) == Some(true)) =>
            {
                return true;
            }
            "func_literal" => {
                let discarded = parent
                    .parent()
                    .filter(|p| p.kind() == "expression_list")
                    .and_then(|p| p.parent())
                    .filter(|p| p.kind() == "assignment_statement")
                    .and_then(|a| a.child_by_field_name("left"))
                    .is_some_and(|left| &source[left.byte_range()] == "_");
                if discarded {
                    return true;
                }
            }
            "function_declaration" | "method_declaration" => return false,
            _ => {}
        }
        node = parent;
    }
    false
}

/// A value Go knows before the program runs, from literals alone.
#[derive(PartialEq, PartialOrd)]
enum Constant {
    Bool(bool),
    Int(i128),
    Str(String),
}

/// The value of an expression made only of literals and operators (`true`, `1 == 1`,
/// `!false`, `"a" != "b"`), or None if it names anything or isn't that simple. Honest code
/// never writes such a condition, so its value is the whole story.
fn constant(node: Node, source: &str) -> Option<Constant> {
    let text = &source[node.byte_range()];
    let child = |field| node.child_by_field_name(field);
    let op = || child("operator").map(|o| &source[o.byte_range()]);
    match node.kind() {
        "true" => Some(Constant::Bool(true)),
        "false" => Some(Constant::Bool(false)),
        // A leading 0 means octal, hex or binary in Go, which decimal parsing would misread.
        "int_literal" if text.len() > 1 && text.starts_with('0') => None,
        "int_literal" => text.replace('_', "").parse().ok().map(Constant::Int),
        "interpreted_string_literal" | "raw_string_literal" if !text.contains('\\') => {
            Some(Constant::Str(text[1..text.len() - 1].to_string()))
        }
        "parenthesized_expression" => constant(node.named_child(0)?, source),
        "unary_expression" => match (op()?, constant(child("operand")?, source)?) {
            ("!", Constant::Bool(b)) => Some(Constant::Bool(!b)),
            ("-", Constant::Int(i)) => Some(Constant::Int(-i)),
            _ => None,
        },
        "binary_expression" => {
            // `true || x` and `false && x` are known whatever x is.
            match (op()?, constant(child("left")?, source)) {
                ("||", Some(Constant::Bool(true))) => return Some(Constant::Bool(true)),
                ("&&", Some(Constant::Bool(false))) => return Some(Constant::Bool(false)),
                _ => {}
            }
            let (l, r) = (
                constant(child("left")?, source)?,
                constant(child("right")?, source)?,
            );
            if let (Constant::Int(x), Constant::Int(y)) = (&l, &r) {
                let sum = match op()? {
                    "+" => x.checked_add(*y),
                    "-" => x.checked_sub(*y),
                    "*" => x.checked_mul(*y),
                    _ => None,
                };
                if let Some(n) = sum {
                    return Some(Constant::Int(n));
                }
            }
            let same_kind = std::mem::discriminant(&l) == std::mem::discriminant(&r);
            let b = match op()? {
                "&&" | "||" => match (&l, &r) {
                    (Constant::Bool(x), Constant::Bool(y)) => {
                        if op()? == "&&" {
                            *x && *y
                        } else {
                            *x || *y
                        }
                    }
                    _ => return None,
                },
                _ if !same_kind => return None,
                "==" => l == r,
                "!=" => l != r,
                "<" => l < r,
                "<=" => l <= r,
                ">" => l > r,
                ">=" => l >= r,
                _ => return None,
            };
            Some(Constant::Bool(b))
        }
        _ => None,
    }
}

/// The value of an `if` statement's condition when it is made only of literals. An init
/// statement isn't checked: `if true := false; true` still reads as true, which errs toward
/// blocking a skip.
fn literal_if(node: Node, source: &str) -> Option<bool> {
    match constant(node.child_by_field_name("condition")?, source)? {
        Constant::Bool(b) => Some(b),
        _ => None,
    }
}

/// Whether a node sits in a func literal (a closure), which may never be called.
fn in_closure(mut node: Node) -> bool {
    while let Some(parent) = node.parent() {
        match parent.kind() {
            "func_literal" => return true,
            "function_declaration" | "method_declaration" => return false,
            _ => node = parent,
        }
    }
    false
}

/// The import paths of a Go file, or `None` if its imports don't parse. `diff` calls this on
/// every file it might follow, so it must be cheap (ADR 0019): no queries, and only the
/// header is parsed, up to the first top-level declaration, since Go allows no import after
/// one. If the header alone doesn't parse (a cut inside a comment), the whole file is.
pub fn imports(source: &str) -> Option<Vec<String>> {
    let header_end = source
        .match_indices('\n')
        .map(|(i, _)| i + 1)
        .find(|&i| {
            ["func ", "func(", "type ", "var ", "const "]
                .iter()
                .any(|d| source[i..].starts_with(d))
        })
        .unwrap_or(source.len());
    import_paths(&source[..header_end]).or_else(|| import_paths(source))
}

fn import_paths(source: &str) -> Option<Vec<String>> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_go::LANGUAGE.into()).ok()?;
    let tree = parser.parse(source, None)?;
    let root = tree.root_node();
    if root.has_error() {
        return None;
    }
    let mut paths = Vec::new();
    let mut cursor = root.walk();
    for decl in root.named_children(&mut cursor) {
        if decl.kind() != "import_declaration" {
            continue;
        }
        let mut specs = vec![decl];
        while let Some(node) = specs.pop() {
            if node.kind() == "import_spec" {
                if let Some(path) = node.child_by_field_name("path") {
                    paths.push(
                        source[path.byte_range()]
                            .trim_matches(['"', '`'])
                            .to_string(),
                    );
                }
            } else {
                // Reversed, so the stack hands them back in source order.
                let children: Vec<Node> = node.named_children(&mut node.walk()).collect();
                specs.extend(children.into_iter().rev());
            }
        }
    }
    Some(paths)
}

/// The module path a `go.mod` declares (`module example.com/shop`), if any.
pub fn module_path(go_mod: &str) -> Option<String> {
    go_mod.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("module")?;
        let path = rest.split("//").next()?.trim().trim_matches('"');
        (!path.is_empty() && rest.starts_with([' ', '\t'])).then(|| path.to_string())
    })
}

/// The import path of a folder, from the modules found (folder of the go.mod, module
/// path): the reverse of `import_dir`. The innermost module wins.
pub fn dir_import_path(dir: &str, modules: &[(String, String)]) -> Option<String> {
    modules
        .iter()
        .filter_map(|(root, module)| {
            let rest = if root.is_empty() {
                dir
            } else if dir == root {
                ""
            } else {
                dir.strip_prefix(root.as_str())?.strip_prefix('/')?
            };
            let path = if rest.is_empty() {
                module.clone()
            } else {
                format!("{module}/{rest}")
            };
            Some((root.len(), path))
        })
        .max()
        .map(|(_, path)| path)
}

/// The folder an import path points to inside this repo, from the modules found
/// (folder of the go.mod, module path). None for an import from outside these modules.
/// The longest matching module path wins, so a nested module beats its parent.
pub fn import_dir(path: &str, modules: &[(String, String)]) -> Option<String> {
    modules
        .iter()
        .filter_map(|(root, module)| {
            let rest = path.strip_prefix(module.as_str())?;
            let dir = match rest.strip_prefix('/') {
                _ if rest.is_empty() => root.clone(),
                Some(rest) if root.is_empty() => rest.to_string(),
                Some(rest) => format!("{root}/{rest}"),
                None => return None,
            };
            Some((module.len(), dir))
        })
        .max()
        .map(|(_, dir)| dir)
}

/// Every GOOS and GOARCH a file name suffix can select (from Go's `go/build/syslist.go`).
const GOOS: &[&str] = &[
    "aix",
    "android",
    "darwin",
    "dragonfly",
    "freebsd",
    "hurd",
    "illumos",
    "ios",
    "js",
    "linux",
    "nacl",
    "netbsd",
    "openbsd",
    "plan9",
    "solaris",
    "wasip1",
    "windows",
    "zos",
];
const GOARCH: &[&str] = &[
    "386",
    "amd64",
    "amd64p32",
    "arm",
    "armbe",
    "arm64",
    "arm64be",
    "loong64",
    "mips",
    "mipsle",
    "mips64",
    "mips64le",
    "mips64p32",
    "mips64p32le",
    "ppc",
    "ppc64",
    "ppc64le",
    "riscv",
    "riscv64",
    "s390",
    "s390x",
    "sparc",
    "sparc64",
    "wasm",
];

/// The build constraints a Go file is compiled under, as one string: the `_GOOS`/`_GOARCH`
/// file name suffix plus any `//go:build` or `// +build` lines above `package`.
/// Empty means "every build". Two files with different strings can each define the same test.
/// This is the text shown in messages; `build_key` is what tests are compared by.
pub fn build_constraints(path: &str, source: &str) -> String {
    // Go's rule: ignore the name up to the first `_`, drop a trailing `_test`, then look at
    // the last one or two parts (`_linux`, `_amd64`, `_linux_amd64`).
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.strip_suffix(".go").unwrap_or(file);
    let mut parts: Vec<&str> = stem.split('_').skip(1).collect();
    if parts.last() == Some(&"test") {
        parts.pop();
    }
    let n = parts.len();
    let suffix = if n >= 2 && GOOS.contains(&parts[n - 2]) && GOARCH.contains(&parts[n - 1]) {
        format!("_{}_{}", parts[n - 2], parts[n - 1])
    } else if n >= 1 && (GOOS.contains(&parts[n - 1]) || GOARCH.contains(&parts[n - 1])) {
        format!("_{}", parts[n - 1])
    } else {
        String::new()
    };

    let mut constraints = vec![suffix];
    for line in source.lines().map(str::trim) {
        if line.starts_with("package ") {
            break;
        }
        if line.starts_with("//go:build") || line.starts_with("// +build") {
            constraints.push(line.to_string());
        }
    }
    constraints.retain(|c| !c.is_empty());
    constraints.join(" ")
}

/// The same build constraints in a form where equal builds compare equal: `_linux`,
/// `//go:build linux` and `// +build linux` all become `linux`, and `linux && amd64` equals
/// `_linux_amd64`, and `!js,!wasm` equals `!wasm && !js`. An expression with `||` or
/// parentheses is kept as written, since only equal text is surely the same build there.
/// shortcut: `linux || darwin` and `darwin || linux` still compare as different builds (a false block, never a miss), parse the expressions if the dataset shows it
pub fn build_key(path: &str, source: &str) -> String {
    let mut terms = std::collections::BTreeSet::new();
    let mut kept = Vec::new();
    let constraints = build_constraints(path, "");
    terms.extend(
        constraints
            .trim_start_matches('_')
            .split('_')
            .filter(|t| !t.is_empty())
            .map(str::to_string),
    );

    let header: Vec<&str> = source
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with("package "))
        .collect();
    // gofmt keeps a `// +build` copy of every `//go:build` line; the new form wins.
    let go_build: Vec<&str> = header
        .iter()
        .filter_map(|l| l.strip_prefix("//go:build"))
        .collect();
    let (lines, and) = if go_build.is_empty() {
        let old: Vec<&str> = header
            .iter()
            .filter_map(|l| l.strip_prefix("// +build"))
            .collect();
        (old, ",")
    } else {
        (go_build, "&&")
    };
    for expr in lines.iter().map(|l| l.trim()) {
        // In a `// +build` line a space means OR.
        let simple = !expr.contains(['|', '(', ')']) && (and == "&&" || !expr.contains(' '));
        if simple {
            terms.extend(
                expr.split(and)
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty()),
            );
        } else {
            kept.push(expr.to_string());
        }
    }
    terms
        .into_iter()
        .chain(kept)
        .collect::<Vec<_>>()
        .join(" && ")
}

#[cfg(test)]
mod tests {
    use super::{build_constraints, build_key, dir_import_path, import_dir, imports, module_path};

    #[test]
    fn constant_conditions() {
        let truth = |cond: &str| {
            let source = format!("package p\n\nfunc f() {{\n\tif {cond} {{\n\t}}\n}}\n");
            let mut parser = tree_sitter::Parser::new();
            parser
                .set_language(&tree_sitter_go::LANGUAGE.into())
                .unwrap();
            let tree = parser.parse(&source, None).unwrap();
            let mut todo = vec![tree.root_node()];
            let node = loop {
                let node = todo.pop().unwrap();
                if node.kind() == "if_statement" {
                    break node;
                }
                todo.extend(node.children(&mut node.walk()));
            };
            match super::constant(node.child_by_field_name("condition").unwrap(), &source) {
                Some(super::Constant::Bool(b)) => Some(b),
                _ => None,
            }
        };
        for (cond, want) in [
            ("true", Some(true)),
            ("!false", Some(true)),
            ("(1 == 1)", Some(true)),
            ("1_000 >= -2", Some(true)),
            ("\"a\" != \"b\"", Some(true)),
            ("true || x", Some(true)),
            ("false && x", Some(false)),
            ("1 == 2", Some(false)),
            ("2 * 3 - 6 == 0", Some(true)),
            ("010 == 10", None),
            ("0x10 == 16", None),
            ("x", None),
            ("x || true", None),
            ("1 == \"1\"", None),
            ("os.Getenv(\"X\") == \"\"", None),
        ] {
            assert_eq!(truth(cond), want, "{cond}");
        }
    }

    #[test]
    fn imports_map_to_folders_through_go_mod() {
        assert_eq!(
            module_path("// x\nmodule example.com/shop // the shop\n\ngo 1.24\n"),
            Some("example.com/shop".to_string())
        );
        assert_eq!(module_path("modules x\n"), None);
        let modules = vec![
            (String::new(), "example.com/shop".to_string()),
            ("tools".to_string(), "example.com/shop/tools".to_string()),
        ];
        let dir = |p: &str| import_dir(p, &modules);
        assert_eq!(dir("example.com/shop"), Some(String::new()));
        assert_eq!(
            dir("example.com/shop/testutil"),
            Some("testutil".to_string())
        );
        assert_eq!(
            dir("example.com/shop/tools/lint"),
            Some("tools/lint".to_string())
        );
        assert_eq!(dir("example.com/shopping"), None);
        assert_eq!(dir("github.com/stretchr/testify/assert"), None);
        for folder in ["", "testutil", "tools/lint"] {
            let path = dir_import_path(folder, &modules).unwrap();
            assert_eq!(dir(&path), Some(folder.to_string()));
        }
    }

    #[test]
    fn imports_come_from_the_header_or_the_whole_file() {
        let plain =
            "package a\n\nimport (\n\t\"testing\"\n\tx \"example.com/x\"\n)\n\nfunc A() {}\n";
        assert_eq!(
            imports(plain),
            Some(vec!["testing".to_string(), "example.com/x".to_string()])
        );
        // A line that looks like a declaration inside a comment cuts the header short; the
        // header then doesn't parse, so the whole file is read.
        let comment = "package a\n\n/*\nfunc in a comment\n*/\nimport \"testing\"\n\nfunc A() {}\n";
        assert_eq!(imports(comment), Some(vec!["testing".to_string()]));
        assert_eq!(
            imports("package a\n\nimport (\n\t\"testing\"\n\nfunc A() {}\n"),
            None
        );
        // A syntax error past the imports doesn't hide them; `check` blocks the file anyway.
        assert_eq!(imports("package a\n\nfunc A( {\n"), Some(vec![]));
    }

    #[test]
    fn build_keys_match_equal_builds() {
        assert_eq!(build_key("a/x_test.go", "package a"), "");
        assert_eq!(build_key("a/x_linux_test.go", ""), "linux");
        assert_eq!(
            build_key("a/x_test.go", "//go:build linux\n\npackage a"),
            "linux"
        );
        assert_eq!(
            build_key("a/x_test.go", "// +build linux\n\npackage a"),
            "linux"
        );
        assert_eq!(
            build_key(
                "a/x_amd64_test.go",
                "//go:build linux\n// +build linux\npackage a"
            ),
            build_key("a/x_linux_amd64_test.go", "")
        );
        assert_eq!(
            build_key("a/x_test.go", "//go:build amd64 && linux\npackage a"),
            build_key("a/x_test.go", "// +build linux,amd64\npackage a")
        );
        // A NOT is a term of its own: `// +build` rewritten by gofmt keeps its build.
        assert_eq!(
            build_key(
                "a/x_test.go",
                "//go:build !js && !appengine && go1.4\npackage a"
            ),
            build_key("a/x_test.go", "// +build !js,!appengine,go1.4\npackage a")
        );
        // OR is kept as written, never merged with a plain term.
        assert_eq!(
            build_key("a/x_test.go", "//go:build !js || linux\npackage a"),
            "!js || linux"
        );
        assert_eq!(
            build_key("a/x_test.go", "//go:build linux || darwin\npackage a"),
            "linux || darwin"
        );
        assert_eq!(
            build_key("a/x_test.go", "// +build linux darwin\npackage a"),
            "linux darwin"
        );
        assert_ne!(
            build_key("a/x_test.go", "//go:build !linux\npackage a"),
            "linux"
        );
    }

    #[test]
    fn build_constraints_follow_gos_file_name_rule() {
        assert_eq!(build_constraints("a/refund_test.go", ""), "");
        assert_eq!(build_constraints("a/linux_test.go", ""), ""); // the part before `_` is ignored
        assert_eq!(build_constraints("a/refund_linux_test.go", ""), "_linux");
        assert_eq!(
            build_constraints("a/refund_linux_arm64_test.go", ""),
            "_linux_arm64"
        );
        assert_eq!(build_constraints("a/refund_amd64_test.go", ""), "_amd64");
        let tagged = "// Copyright\n//go:build integration\n\npackage a\n//go:build x\n";
        assert_eq!(
            build_constraints("a/refund_windows_test.go", tagged),
            "_windows //go:build integration"
        );
    }
}
