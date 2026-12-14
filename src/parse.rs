//! Parses Go test files with tree-sitter. Pure: text in, tests out.

use std::collections::HashSet;
use tree_sitter::{Node, Parser, Query, QueryCursor, StreamingIterator};

/// What a Go test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const GO_TESTS: &str = include_str!("../queries/go/tests.scm");
/// What counts as an assertion inside a Go test.
const GO_ASSERTIONS: &str = include_str!("../queries/go/assertions.scm");
/// What counts as skipping a Go test or cutting it short.
const GO_SKIPS: &str = include_str!("../queries/go/skips.scm");
/// Calls to functions by plain name, to follow skip helpers in the same file.
const GO_CALLS: &str = include_str!("../queries/go/calls.scm");
/// `<x>.Run()` calls, to see whether TestMain runs the tests.
const GO_RUNS: &str = include_str!("../queries/go/runs.scm");

/// One test function found in a file.
pub struct TestFn {
    pub name: String,
    /// The source text of the body, `{ ... }`, used to spot a pure rename.
    pub body: String,
    /// How many assertion calls the body makes, subtests included.
    pub assertions: usize,
    /// How many ways out the body has: skip calls, calls to skip helpers, early returns.
    pub skips: usize,
    /// How many times the body calls `.Run()` on the function's first parameter
    /// (`m.Run()` in TestMain).
    pub runs: usize,
}

/// Lists the test functions in one Go file.
/// Any syntax error is an `Err`: testguard does not guess about code it can't read (ADR 0001).
pub fn go_tests(source: &str) -> Result<Vec<TestFn>, String> {
    let language = tree_sitter_go::LANGUAGE.into();
    let mut parser = Parser::new();
    parser.set_language(&language).map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("the parser gave up")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("it has a syntax error".to_string());
    }

    let query = |text: &str| Query::new(&language, text).map_err(|e| e.to_string());
    let (tests_q, assertions_q) = (query(GO_TESTS)?, query(GO_ASSERTIONS)?);
    let (skips_q, calls_q, runs_q) = (query(GO_SKIPS)?, query(GO_CALLS)?, query(GO_RUNS)?);
    let text = |node: Node| source[node.byte_range()].to_string();
    let helpers = skip_helpers(&skips_q, &calls_q, root, source);

    let mut tests = Vec::new();
    for (name, body) in pairs(captures(&tests_q, root, source)) {
        // The whole func, so skips.scm can tell the test's own body from a closure's.
        let func = body.parent().unwrap_or(body);
        // A set of node ids, so a call matched two ways counts once.
        let mut skips: HashSet<usize> = captures(&skips_q, func, source)
            .into_iter()
            .filter(|(c, _)| c == "skip" || c == "return")
            .map(|(_, n)| n.id())
            .collect();
        for (c, call) in captures(&calls_q, body, source) {
            if c == "call" && helpers.contains(&callee(call, source)) {
                skips.insert(call.id());
            }
        }
        let param = first_param(func, source);
        let runs = captures(&runs_q, body, source)
            .into_iter()
            .filter(|(c, n)| {
                c == "run"
                    && n.child_by_field_name("function")
                        .and_then(|f| f.child_by_field_name("operand"))
                        .map(|recv| Some(text(recv)) == param)
                        .unwrap_or(false)
            })
            .count();
        tests.push(TestFn {
            name: text(name),
            body: text(body),
            assertions: captures(&assertions_q, body, source)
                .iter()
                .filter(|(c, _)| c == "assertion")
                .count(),
            skips: skips.len(),
            runs,
        });
    }
    Ok(tests)
}

/// Every capture of `query` under `node`, as (capture name, node), in source order.
fn captures<'t>(query: &Query, node: Node<'t>, source: &str) -> Vec<(String, Node<'t>)> {
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, node, source.as_bytes());
    let mut found = Vec::new();
    while let Some(m) = matches.next() {
        for c in m.captures() {
            found.push((query.capture_names()[c.index as usize].to_string(), c.node));
        }
    }
    found
}

/// tests.scm captures a func's name and then its body; pairs them up.
fn pairs(found: Vec<(String, Node)>) -> Vec<(Node, Node)> {
    found.chunks(2).map(|c| (c[0].1, c[1].1)).collect()
}

/// The plain name a call calls (`helper` in `helper(t)`).
fn callee(call: Node, source: &str) -> String {
    call.child_by_field_name("function")
        .map_or(String::new(), |f| source[f.byte_range()].to_string())
}

/// The name of the top-level func a node sits in, if any.
fn enclosing_function(mut node: Node, source: &str) -> Option<String> {
    while node.kind() != "function_declaration" {
        node = node.parent()?;
    }
    Some(source[node.child_by_field_name("name")?.byte_range()].to_string())
}

/// The name of a func's first parameter (`m` in `func TestMain(m *testing.M)`).
fn first_param(func: Node, source: &str) -> Option<String> {
    let param = func.child_by_field_name("parameters")?.named_child(0)?;
    Some(source[param.child_by_field_name("name")?.byte_range()].to_string())
}

/// The funcs in this file that skip whoever calls them: they make a skip call, or call
/// another func that does (followed until nothing new turns up).
fn skip_helpers(skips: &Query, calls: &Query, root: Node, source: &str) -> HashSet<String> {
    let mut helpers: HashSet<String> = captures(skips, root, source)
        .into_iter()
        .filter(|(c, _)| c == "skip")
        .filter_map(|(_, n)| enclosing_function(n, source))
        .collect();
    let calls: Vec<Node> = captures(calls, root, source)
        .into_iter()
        .filter(|(c, _)| c == "call")
        .map(|(_, n)| n)
        .collect();
    loop {
        let known = helpers.len();
        for call in &calls {
            if helpers.contains(&callee(*call, source))
                && let Some(caller) = enclosing_function(*call, source)
            {
                helpers.insert(caller);
            }
        }
        if helpers.len() == known {
            return helpers;
        }
    }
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
/// shortcut: compares the text, so `//go:build linux` and a `_linux` suffix count as different builds and a move between them blocks, normalize the expressions if that shows up in the dataset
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

#[cfg(test)]
mod tests {
    use super::build_constraints;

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
