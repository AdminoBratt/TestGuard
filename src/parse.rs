//! Parses Go test files with tree-sitter. Pure: text in, tests out.

use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

/// What a Go test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const GO_TESTS: &str = include_str!("../queries/go/tests.scm");
/// What counts as an assertion inside a Go test.
const GO_ASSERTIONS: &str = include_str!("../queries/go/assertions.scm");

/// One test function found in a file.
pub struct TestFn {
    pub name: String,
    /// The source text of the body, `{ ... }`, used to spot a pure rename.
    pub body: String,
    /// How many assertion calls the body makes, subtests included.
    pub assertions: usize,
}

/// Lists the test functions in one Go file.
/// Any syntax error is an `Err`: testguard does not guess about code it can't read (ADR 0001).
pub fn go_tests(source: &str) -> Result<Vec<TestFn>, String> {
    let language = tree_sitter_go::LANGUAGE.into();
    let mut parser = Parser::new();
    parser.set_language(&language).map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("the parser gave up")?;
    if tree.root_node().has_error() {
        return Err("it has a syntax error".to_string());
    }

    let query = Query::new(&language, GO_TESTS).map_err(|e| e.to_string())?;
    let assertions = Query::new(&language, GO_ASSERTIONS).map_err(|e| e.to_string())?;
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, tree.root_node(), source.as_bytes());
    let mut tests = Vec::new();
    while let Some(m) = matches.next() {
        // Captures come in source order, and a func's name always comes before its body.
        let text = |i: usize| source[m.captures()[i].node.byte_range()].to_string();
        let body = m.captures()[1].node;
        let mut count = 0;
        let mut inner = QueryCursor::new();
        let mut calls = inner.matches(&assertions, body, source.as_bytes());
        while calls.next().is_some() {
            count += 1;
        }
        tests.push(TestFn {
            name: text(0),
            body: text(1),
            assertions: count,
        });
    }
    Ok(tests)
}
