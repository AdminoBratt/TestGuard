//! Parses Go test files with tree-sitter. Pure: text in, tests out.

use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

/// What a Go test looks like, as tree-sitter patterns (ADR 0003). Baked into the binary.
const GO_TESTS: &str = include_str!("../queries/go/tests.scm");

/// One test function found in a file.
pub struct TestFn {
    pub name: String,
    /// The source text of the body, `{ ... }`, used to spot a pure rename.
    pub body: String,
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
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, tree.root_node(), source.as_bytes());
    let mut tests = Vec::new();
    while let Some(m) = matches.next() {
        // Captures come in source order, and a func's name always comes before its body.
        let text = |i: usize| source[m.captures()[i].node.byte_range()].to_string();
        tests.push(TestFn {
            name: text(0),
            body: text(1),
        });
    }
    Ok(tests)
}
