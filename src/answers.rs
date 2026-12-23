//! Whether a helper of the tests returns a value, and still by the same code (ADR 0053). Pure:
//! text in, answers out.

use crate::expected::{own_code, value};
use crate::python::parse;
use tree_sitter::Node;

/// Whether the function returns or yields a value, not a function inside it. A lambda and a second name
/// for a function (`same = equal`) always do.
pub fn gives_value(text: &str) -> bool {
    let Ok(tree) = parse(text) else { return false };
    let mut def = tree.root_node().named_child(0);
    if let Some(d) = def.filter(|d| d.kind() == "decorated_definition") {
        def = d.child_by_field_name("definition");
    }
    let Some(def) = def.filter(|d| d.kind() == "function_definition") else {
        return true;
    };
    let body = def.child_by_field_name("body").map(own_code);
    let mut body = body.into_iter().flatten();
    body.any(|n| matches!(n.kind(), "return_statement" | "yield") && n.named_child(0).is_some())
}

/// Whether two texts are the same code: comments, docstrings, type hints, quote style, spacing,
/// and the brackets and commas a formatter adds don't count.
pub fn same_code(a: &str, b: &str) -> bool {
    let tokens = |text| Some(tokens(parse(text).ok()?.root_node(), text));
    a == b || tokens(a).is_some_and(|a| Some(a) == tokens(b))
}

/// The tokens of `root`, with a mark before each statement and after each block.
fn tokens(root: Node, source: &str) -> Vec<String> {
    let mut out = Vec::new();
    // None is the end of a block.
    let mut stack = vec![Some(root)];
    while let Some(next) = stack.pop() {
        let Some(n) = next else {
            out.push("}".to_string());
            continue;
        };
        let next = n.next_sibling().map_or("", |next| next.kind());
        let parent = n.parent();
        let of = |kinds: &[&str]| parent.is_some_and(|p| kinds.contains(&p.kind()));
        let docstring = n.kind() == "expression_statement"
            && n.named_child_count() == 1
            && n.named_child(0).is_some_and(|c| c.kind() == "string");
        let skipped = match n.kind() {
            "comment" | "type" => true,
            ":" | "->" => next == "type",
            // `(x,)` is a tuple, and `(x)` isn't.
            "," => matches!(next, ")" | "]" | "}") && !of(&["tuple"]),
            "(" | ")" => {
                of(&["parenthesized_expression"])
                    && parent.and_then(|p| p.parent()).is_some_and(|p| {
                        matches!(
                            p.kind(),
                            "assignment"
                                | "return_statement"
                                | "lambda"
                                | "argument_list"
                                | "keyword_argument"
                                | "assert_statement"
                                | "if_statement"
                        )
                    })
            }
            _ => docstring,
        };
        if skipped {
            continue;
        }
        if of(&["block", "module"]) {
            out.push(";".to_string());
        }
        if n.kind() == "string" {
            out.push(value(n, source).text);
        } else if n.child_count() == 0 {
            out.push(source[n.byte_range()].to_string());
        } else {
            if n.kind() == "block" {
                stack.push(None);
            }
            let children: Vec<Node> = n.children(&mut n.walk()).collect();
            stack.extend(children.into_iter().rev().map(Some));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{gives_value, same_code};

    #[test]
    fn only_looks_are_the_same_code() {
        let code = "def f(a, b):\n    if a:\n        a = 'x'\n    return g(a, b)\n";
        let looks = "def f(a: int, b) -> str:\n    \"\"\"Doc.\"\"\"\n    if (a):  # why\n        \
                     a = (\"x\")\n    return g(\n        a,\n        b,\n    )\n";
        assert!(same_code(code, looks));
        for (from, to) in [
            ("'x'", "'y'"),
            ("a, b)\n", "b, a)\n"),
            // Now in the `if`.
            ("    return", "        return"),
            ("return g(a, b)", "return\n    g(a, b)"),
            ("def f(a, b)", "@cache\ndef f(a, b)"),
            ("def f(a, b)", "def f(a, b=1)"),
        ] {
            assert!(
                !same_code(code, &code.replacen(from, to, 1)),
                "{from} to {to}"
            );
        }
        assert!(!same_code("f = lambda: (x,)", "f = lambda: (x)"));
        assert!(!same_code(
            "f = lambda: (a + b) * c",
            "f = lambda: a + b * c"
        ));
        assert!(!same_code("f = lambda: x[1:]", "f = lambda: x[:1]"));
    }

    #[test]
    fn a_value_is_the_functions_own() {
        assert!(gives_value(
            "@cache\nasync def f():\n    if x:\n        return 1\n"
        ));
        assert!(gives_value("f = lambda: 1"));
        assert!(gives_value("def f():\n    yield 1\n"));
        assert!(!gives_value("def f():\n    return\n"));
        assert!(!gives_value(
            "def f():\n    def g():\n        return 1\n    use(g)\n"
        ));
    }
}
