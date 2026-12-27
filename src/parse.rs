//! Runs tree-sitter queries.

use std::collections::HashMap;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

/// Every match of `query` under `node`, as its captures by name.
pub(crate) fn matches<'t>(
    query: &Query,
    node: Node<'t>,
    source: &str,
) -> Vec<HashMap<String, Node<'t>>> {
    collect(query, QueryCursor::new(), node, source)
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
}

fn collect<'t>(
    query: &Query,
    mut cursor: QueryCursor,
    node: Node<'t>,
    source: &str,
) -> Vec<HashMap<String, Node<'t>>> {
    let mut found = cursor.matches(query, node, source.as_bytes());
    let mut all = Vec::new();
    while let Some(m) = found.next() {
        let names = query.capture_names();
        all.push(
            m.captures()
                .iter()
                .map(|c| (names[c.index as usize].to_string(), c.node))
                .collect(),
        );
    }
    all
}
