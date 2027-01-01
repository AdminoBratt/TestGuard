//! Whether a changed Python check still says at least what the old one said: the same check
//! written another way, or a stricter one (ADR 0057). Pure: the texts of checks in, a verdict out.

use crate::python::{always, call_name, children, parse, unwrap};
use std::collections::HashMap;
use tree_sitter::Node;

/// Takes out of `gone` the checks that others in `added` make up for, and those out of `added`.
/// Each part of an `and` counts as a check of its own, and makes up for one part.
pub fn take_met(gone: &mut Vec<&String>, added: &mut Vec<&String>) {
    // By what it demands, each part of the added checks: its number and the check it is in. A
    // lookup, since a test can change thousands of checks at once.
    let mut demands: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
    let mut parts = 0;
    for (i, check) in added.iter().enumerate() {
        for part in read(check, implied) {
            for demand in part {
                demands.entry(demand).or_default().push((parts, i));
            }
            parts += 1;
        }
    }
    let mut free = vec![true; parts];
    let mut used = vec![false; added.len()];
    let mut met = |check: &str| {
        let mut mine: Vec<(usize, usize)> = Vec::new();
        let old = read(check, plain);
        for part in &old {
            let mut by = demands.get(part).into_iter().flatten();
            match by.find(|m| free[m.0] && !mine.contains(m)) {
                Some(m) => mine.push(*m),
                None => return false,
            }
        }
        for (part, i) in mine {
            free[part] = false;
            used[i] = true;
        }
        !old.is_empty()
    };
    // Only the old check is read as a plain one: a new `self.assertEqual` may be a fake that the
    // class or its base has.
    gone.retain(|check| !met(check) && !bare(check).is_some_and(|c| met(&c)));
    let mut used = used.iter();
    added.retain(|_| used.next() == Some(&false));
}

/// What `of` gives for `a` and for `b` of `a and b`; empty when the text isn't one expression.
fn read<T>(check: &str, of: fn(Node, &str) -> T) -> Vec<T> {
    let Ok(tree) = parse(check) else {
        return Vec::new();
    };
    let mut todo = match children(tree.root_node())[..] {
        [one] if one.kind() == "expression_statement" => children(one),
        _ => return Vec::new(),
    };
    if todo.len() != 1 {
        return Vec::new();
    }
    let mut out = Vec::new();
    while let Some(node) = todo.pop().map(unwrap) {
        let operator = node.child_by_field_name("operator");
        match operator.is_some_and(|o| node.kind() == "boolean_operator" && o.kind() == "and") {
            true => todo.extend(children(node)),
            false => out.push(of(node, check)),
        }
    }
    out
}

/// A unittest assertion that `check_text` leaves as it is written, as the plain `assert` or pytest
/// call that checks the same: `self.assertLess(a, b)` as `(a) < (b)`, without its message
/// (ADR 0075). `None` for any other check.
fn bare(check: &str) -> Option<String> {
    let name = check.trim_start().strip_prefix("self.assert")?;
    let name = &name[..name.find('(')?];
    let (operator, sides) = match name {
        "DictEqual" | "ListEqual" | "TupleEqual" | "SetEqual" | "MultiLineEqual"
        | "SequenceEqual" => ("==", 2),
        "Less" => ("<", 2),
        "LessEqual" => ("<=", 2),
        "Greater" => (">", 2),
        "GreaterEqual" => (">=", 2),
        "IsNotNone" => ("is not None", 1),
        "False" => ("not", 1),
        "Raises" | "RaisesRegex" => ("raises", if name == "Raises" { 1 } else { 2 }),
        _ => return None,
    };
    let tree = parse(check).ok()?;
    let [statement] = children(tree.root_node())[..] else {
        return None;
    };
    let call = statement.named_child(0).filter(|c| c.kind() == "call")?;
    let mut args = children(call.child_by_field_name("arguments")?);
    args.retain(|a| a.kind() != "comment");
    // A message, by name or last, is only for who reads the failure. `assertRaises` takes the code
    // to run there instead, which the new check doesn't show.
    let message = |a: &Node| {
        let name = a.child_by_field_name("name");
        a.kind() == "keyword_argument" && name.is_some_and(|n| &check[n.byte_range()] == "msg")
    };
    args.retain(|a| !message(a));
    let most = if operator == "raises" {
        sides
    } else {
        sides + 1
    };
    let odd = |a: &Node| a.kind() == "keyword_argument" || a.kind().ends_with("splat");
    if args.len() < sides || args.len() > most || args.iter().any(odd) {
        return None;
    }
    let text = |i: usize| &check[args[i].byte_range()];
    Some(match (operator, sides) {
        ("raises", 1) => format!("pytest.raises({})", text(0)),
        ("raises", _) => format!("pytest.raises({}, match={})", text(0), text(1)),
        ("not", _) => format!("not ({})", text(0)),
        (_, 1) => format!("({}) {operator}", text(0)),
        _ => format!("({}) {operator} ({})", text(0), text(1)),
    })
}

/// The code without what doesn't change its meaning: layout, needless parentheses, the last
/// comma, and how a string is quoted, prefixed with `u` or split up.
fn plain(node: Node, source: &str) -> String {
    let node = unwrap(node);
    if let Some(text) = literal(node, source) {
        return text;
    }
    // The words of an f-string aren't nodes of their own, so it counts as written.
    if node.child_count() == 0 || node.kind() == "string" {
        return source[node.byte_range()].to_string();
    }
    let mut kids: Vec<Node> = node.children(&mut node.walk()).collect();
    // `x[1,]` is not `x[1]`; anywhere else the kind of the node says it all.
    let keep = node.kind() == "subscript";
    kids.retain(|c| c.kind() != "comment" && (keep || c.kind() != ","));
    let kids: Vec<String> = kids.iter().map(|c| plain(*c, source)).collect();
    written(node.kind(), &kids)
}

fn written(kind: &str, kids: &[impl AsRef<str>]) -> String {
    let kids: Vec<&str> = kids.iter().map(|k| k.as_ref()).collect();
    format!("({kind} {})", kids.join("\u{1}"))
}

/// A string literal's prefix and content; `None` for an f-string that fills something in.
fn literal(node: Node, source: &str) -> Option<String> {
    let pieces = match node.kind() {
        "string" => vec![node],
        "concatenated_string" => children(node),
        _ => return None,
    };
    let (mut prefixes, mut contents) = (Vec::new(), Vec::new());
    for piece in pieces {
        let kids: Vec<Node> = piece.children(&mut piece.walk()).collect();
        let [start, .., end] = kids[..] else {
            return None;
        };
        if kids.iter().any(|c| c.kind() == "interpolation") {
            return None;
        }
        contents.push(&source[start.end_byte()..end.start_byte()]);
        let mut prefix = source[start.byte_range()].to_lowercase();
        prefix.retain(|c| c.is_alphabetic() && c != 'u');
        prefixes.push(prefix);
    }
    prefixes.dedup();
    let [prefix] = &mut prefixes[..] else {
        return None;
    };
    let escapes = contents.iter().any(|c| c.contains('\\'));
    // `"\1" "2"` is not `"\12"`.
    let between = if escapes && !prefix.contains('r') {
        "\u{1}"
    } else {
        ""
    };
    if !escapes {
        prefix.retain(|c| c != 'r');
    }
    Some(format!("{prefix}'{}'", contents.join(between)))
}

/// Whether the literal is surely truthy. `f"{x}"`, `[*x]` and a string of only `\` at line ends
/// can be empty.
fn truthy(literal: Node, source: &str) -> bool {
    let kids = children(literal);
    match literal.kind() {
        "true" | "integer" => always(literal, true, source),
        "string" => kids.iter().any(|c| {
            let mut text = source[c.byte_range()].chars();
            c.kind() == "string_content" && text.any(|c| c != '\\' && !c.is_whitespace())
        }),
        "tuple" | "list" | "set" | "dictionary" => {
            kids.iter().any(|c| !c.kind().ends_with("_splat"))
        }
        _ => false,
    }
}

/// The check itself and those that can't fail where it passes, each as `plain` writes it.
fn implied(node: Node, source: &str) -> Vec<String> {
    let mut out = vec![plain(node, source)];
    match node.kind() {
        "comparison_operator" if node.child_count() == 3 => {
            let sides = [node.child(0), node.child(2)].map(|n| n.map(unwrap));
            let op = node.child(1).map_or("", |o| &source[o.byte_range()]);
            let ([Some(a), Some(b)], "==" | "is") = (sides, op) else {
                return out;
            };
            for (x, value) in [(a, b), (b, a)] {
                let (left, right) = (plain(x, source), plain(value, source));
                // `x is None`: `x == None`.
                if op == "is" && matches!(value.kind(), "true" | "false" | "none") {
                    out.push(written("comparison_operator", &[&left, "==", &right]));
                    out.push(written("comparison_operator", &[&right, "==", &left]));
                }
                // `x == 5`: `x`, and `x == 0`: `not x`.
                if always(value, false, source) {
                    out.push(written("not_operator", &["not", &left]));
                }
                if truthy(value, source) {
                    out.push(left);
                }
            }
        }
        "call" => {
            let parts = ["function", "arguments"].map(|f| node.child_by_field_name(f));
            let [Some(function), Some(arguments)] = parts else {
                return out;
            };
            let call = |function: &str, arguments: &str| written("call", &[function, arguments]);
            let name = call_name(node, source);
            // `pytest.raises(E, match="x")`: `pytest.raises(E)`.
            let called = &source[function.byte_range()];
            if matches!(
                called,
                "raises" | "warns" | "pytest.raises" | "pytest.warns"
            ) {
                let mut args = children(arguments);
                args.retain(|a| {
                    let name = a.child_by_field_name("name");
                    name.is_none_or(|n| &source[n.byte_range()] != "match")
                });
                let args = args.iter().map(|a| plain(*a, source));
                let args: Vec<String> = ["(".to_string()]
                    .into_iter()
                    .chain(args)
                    .chain([")".to_string()])
                    .collect();
                let args = written("argument_list", &args);
                out.push(call(&plain(function, source), &args));
            }
            // `m.assert_called_once_with(5)`: `m.assert_called_with(5)`, `m.assert_called()`.
            let (same, any): (&[&str], &[&str]) = match name {
                "assert_called_once_with" => (
                    &["assert_called_with", "assert_any_call"],
                    &["assert_called_once", "assert_called"],
                ),
                "assert_called_with" => (&["assert_any_call"], &["assert_called"]),
                "assert_called_once" => (&[], &["assert_called"]),
                _ => return out,
            };
            if let Some(mock) = function.child_by_field_name("object") {
                let mock = plain(mock, source);
                let method = |name| written("attribute", &[&mock, ".", name]);
                let arguments = plain(arguments, source);
                out.extend(same.iter().map(|m| call(&method(m), &arguments)));
                let none = written("argument_list", &["(", ")"]);
                out.extend(any.iter().map(|m| call(&method(m), &none)));
            }
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    fn left(old: &[&str], new: &[&str]) -> usize {
        let owned = |c: &[&str]| c.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        let (old, new) = (owned(old), owned(new));
        let mut gone = old.iter().collect();
        super::take_met(&mut gone, &mut new.iter().collect());
        gone.len()
    }

    fn quiet(old: &str, new: &[&str]) -> bool {
        left(&[old], new) == 0
    }

    #[test]
    fn the_same_check_or_a_stricter_one() {
        for (old, new) in [
            ("f() == {'a': 1}", "f() == ( { \"a\": 1, } )"),
            ("f() == u'ab'", "f() == 'a' 'b'"),
            ("f() == r'a.b'", "f() == ('a.b')"),
            ("f() == r'a\\.' r'b'", "f() == r'a\\.b'"),
            ("f(a, b)", "f( a, b, )"),
            ("x", "x == 5"),
            ("x", "[1] == x"),
            ("x", "x is True"),
            ("x", "x == f'a{y}'"),
            ("x", "x == {'a': 1, **y}"),
            ("x", "y and x"),
            ("not x", "x == 0"),
            ("not x", "[] == x"),
            ("x == None", "x is None"),
            ("pytest.raises(E)", "pytest.raises(E, match=m)"),
            ("m.f.assert_called()", "m.f.assert_called_once_with(1)"),
            ("m.assert_called_with(1)", "m.assert_called_once_with(1)"),
            (
                "m.assert_called_once()",
                "m.assert_called_once_with(1, a=2)",
            ),
            ("m.assert_any_call(1)", "m.assert_called_with(1)"),
            ("None == x", "x is None"),
            ("self.assertLess(f(a), 5)", "f(a) < 5"),
            ("self.assertLess(f(a), 5, 'why')", "f(a) < 5"),
            ("self.assertLess(f(a), 5, msg=m)", "f(a) < 5"),
            ("self.assertLess(f(a), 5)", "self.assertLess( f(a), 5, )"),
            ("self.assertFalse(f(x))", "not f(x)"),
            ("self.assertFalse(f(x))", "f(x) is False"),
            ("self.assertFalse(x or y)", "not (x or y)"),
            ("self.assertIsNotNone(x)", "x is not None"),
            ("self.assertDictEqual(x, {'a': 1})", "x == {'a': 1}"),
            ("self.assertRaises(E)", "pytest.raises(E)"),
            ("self.assertRaises(E)", "pytest.raises(E, match='a')"),
            (
                "self.assertRaisesRegex(E, 'a')",
                "pytest.raises(E, match='a')",
            ),
        ] {
            assert!(quiet(old, &[new]), "{old} to {new}");
        }
        assert!(quiet("x and y", &["y", "x"]));
    }

    #[test]
    fn a_looser_or_different_check() {
        for (old, new) in [
            ("x == 5", "x"),
            ("x", "x == 0"),
            ("x", "x != 5"),
            ("x", "x == y"),
            ("x", "x == f'{y}'"),
            ("x", "x == '\\ '"),
            ("x", "x == [*y]"),
            ("x", "x == (*y,)"),
            ("x", "x == {*y}"),
            ("x", "x == {**y}"),
            ("client.warns(E)", "client.warns(E, match=m)"),
            ("x", "x or y"),
            ("x and y", "x"),
            ("not x", "x == 1"),
            ("x == 5", "(x == 5) is not None"),
            ("x is None", "x == None"),
            ("x == 1", "x is 1"),
            ("f() == 'a b'", "f() == 'a' 'c'"),
            ("f() == '\\1' '2'", "f() == '\\12'"),
            ("f() == '\\n'", "f() == r'\\n'"),
            ("f() == b'a'", "f() == 'a'"),
            ("f() == '{x}'", "f() == f'{x}'"),
            ("f() == f'5\\n{x}'", "f() == f'6\\n{x}'"),
            ("f() == f'{x:>{w}}'", "f() == f'{x:<{w}}'"),
            ("x[1,]", "x[1]"),
            ("f() == (1,)", "f() == (1)"),
            ("'a' in f()", "'ab' in f()"),
            ("pytest.raises(E, match=m)", "pytest.raises(E)"),
            ("pytest.raises(E, match=m)", "pytest.raises(E, match=n)"),
            ("pytest.raises(E)", "pytest.raises(F, match=m)"),
            ("m.assert_called()", "n.assert_called_once()"),
            ("m.assert_called_with(1)", "m.assert_called_once()"),
            ("m.assert_called_with(1)", "m.assert_called_once_with(2)"),
            ("m.assert_called_with(1)", "m.assert_any_call(1)"),
            ("pytest.raises(E)", "self.assertRaises(E)"),
            ("f(a) < 5", "self.assertLess(f(a), 5)"),
            ("self.assertLess(x, 5)", "x < 6"),
            ("self.assertLess(x, 5)", "x"),
            ("self.assertLess(x, 5)", "x <= 5"),
            ("self.assertFalse(x)", "x"),
            ("self.assertFalse(x or y)", "not x or y"),
            ("self.assertRaises(E, f, 1)", "pytest.raises(E)"),
            ("self.assertRaisesRegex(E, 'a')", "pytest.raises(E)"),
            ("self.assertRaises(E)", "pytest.raises(Exception)"),
            ("self.assertLess(*x)", "x < 5"),
            ("self.assertAlmostEqual(x, 5)", "x == 5"),
            ("client.assertLess(x, 5)", "x < 5"),
        ] {
            assert!(!quiet(old, &[new]), "{old} to {new}");
        }
        // One new check can't stand in for two.
        assert_eq!(left(&["x", "x"], &["x == 5"]), 1);
        assert_eq!(left(&["x", "x"], &["x == 5", "x and y"]), 0);
    }
}
