//! What the names Python checks compare with are set to: the `5` behind `expected` in
//! `expected = 5; assert total() == expected` (ADR 0050). Pure: syntax nodes in, values out.

use crate::python::{children, decorators, flatten, parametrizes, positional, unwrap};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use tree_sitter::Node;

/// One value a name gets.
pub struct Value {
    /// As written, without the spacing, comments and quote style.
    pub text: String,
    /// Made of literals (`5`, `{"total": 5}`, `[]`), with no call.
    pub literal: bool,
    /// One case of `parametrize` rows or of a table the test loops over.
    pub case: bool,
}

/// A name the checks of a test compare with, and what it is set to.
#[derive(Clone)]
pub struct Expected {
    pub name: String,
    /// Empty when nothing testguard reads sets it (an import, a default argument).
    pub values: Vec<Arc<Vec<Value>>>,
}

/// What a name is bound to: the whole expression, or one column of a list of cases.
#[derive(Clone, Copy)]
struct Bound<'t> {
    node: Node<'t>,
    column: Option<Column>,
}

/// Which of the names each case is unpacked into; `alone` when there is just one, not unpacked.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Column {
    at: usize,
    alone: bool,
}

type Names<'t> = HashMap<String, Vec<Bound<'t>>>;

/// The values already read, by the node's id and the column.
type Read = HashMap<(usize, Option<Column>), Arc<Vec<Value>>>;

/// The names of one file: module constants and fixtures as `WANT`, class attributes and what a
/// `setUp` sets as `TestPay::WANT`.
pub struct Scope<'t, 's> {
    source: &'s str,
    names: Names<'t>,
    /// Many tests share one big table, so each is read once.
    read: RefCell<Read>,
}

impl<'t, 's> Scope<'t, 's> {
    pub fn new(root: Node<'t>, source: &'s str) -> Self {
        let mut names = Names::new();
        scope_names(root, "", source, &mut names);
        Scope {
            source,
            names,
            read: RefCell::default(),
        }
    }

    /// What the module sets `name` to last, as written.
    pub fn assigned(&self, name: &str) -> Option<&'s str> {
        let last = self.names.get(name)?.last()?;
        Some(&self.source[last.node.byte_range()])
    }

    /// What each of the names `compared` in the test `def` is set to. `prefix` is the classes
    /// around it (`TestPay::`).
    pub fn expected(&self, compared: &[String], def: Node<'t>, prefix: &str) -> Vec<Expected> {
        if compared.is_empty() {
            return Vec::new();
        }
        let mut local = Names::new();
        // Its own decorators and those of the classes around it.
        let mut around = def.parent();
        while let Some(wrapper) = around {
            around = wrapper.parent();
            if wrapper.kind() != "decorated_definition" {
                continue;
            }
            for decorator in children(wrapper).iter().filter(|c| c.kind() == "decorator") {
                for (names, values) in parametrizes(*decorator, self.source) {
                    let names = argument_names(names, self.source);
                    for (at, name) in names.iter().enumerate() {
                        let alone = names.len() == 1;
                        let column = Some(Column { at, alone });
                        let bound = Bound {
                            node: values,
                            column,
                        };
                        local.entry(name.clone()).or_default().push(bound);
                    }
                }
            }
        }
        if let Some(body) = def.child_by_field_name("body") {
            assignments(body, self.source, &mut local);
        }
        let mut out = Vec::new();
        for name in compared {
            let attribute = name.strip_prefix("self.").or(name.strip_prefix("cls."));
            let in_class = format!("{prefix}{}", attribute.unwrap_or(name));
            let module = self.names.get(name);
            let bound = local.get(name).or(self.names.get(&in_class)).or(module);
            let bound = bound.map_or(&[][..], Vec::as_slice);
            out.push(Expected {
                name: name.clone(),
                values: bound
                    .iter()
                    .map(|b| self.values(*b, &local, prefix))
                    .collect(),
            });
        }
        out
    }

    fn values(&self, bound: Bound<'t>, local: &Names<'t>, prefix: &str) -> Arc<Vec<Value>> {
        let mut node = unwrap(bound.node);
        // `for case, want in CASES` or `in self.CASES`
        if bound.column.is_some() && matches!(node.kind(), "identifier" | "attribute") {
            let name = &self.source[node.byte_range()];
            let attribute = name.strip_prefix("self.").or(name.strip_prefix("cls."));
            let in_class = attribute.and_then(|a| self.names.get(&format!("{prefix}{a}")));
            let table = local.get(name).or(in_class).or(self.names.get(name));
            if let Some(
                [
                    Bound {
                        node: table,
                        column: None,
                    },
                ],
            ) = table.map(Vec::as_slice)
            {
                node = unwrap(*table);
            }
        }
        let key = (node.id(), bound.column);
        if let Some(found) = self.read.borrow().get(&key) {
            return found.clone();
        }
        let nodes = match bound.column {
            None => vec![node],
            Some(column) if matches!(node.kind(), "list" | "tuple") => children(node)
                .into_iter()
                .filter_map(|case| cell(case, column))
                .collect(),
            Some(_) => Vec::new(),
        };
        let read = |n: &Node| Value {
            case: bound.column.is_some(),
            ..value(*n, self.source)
        };
        let found: Arc<Vec<Value>> = Arc::new(nodes.iter().map(read).collect());
        self.read.borrow_mut().insert(key, found.clone());
        found
    }
}

/// The value `column` gets from one case: `5` in `((2, 2), 5)` or `pytest.param((2, 2), 5)`.
fn cell(case: Node, column: Column) -> Option<Node> {
    match case.kind() {
        "comment" | "list_splat" => None,
        "call" if !column.alone || positional(case).len() == 1 => {
            positional(case).get(column.at).copied()
        }
        _ if column.alone => Some(case),
        "tuple" | "list" => children(case).get(column.at).copied(),
        _ => None,
    }
}

/// `items` and `want` from `"items, want"`, `("items", "want")` or `["items", "want"]`.
fn argument_names(names: Node, source: &str) -> Vec<String> {
    source[names.byte_range()]
        .split(',')
        .map(|n| n.replace(|c: char| !c.is_alphanumeric() && c != '_', ""))
        .filter(|n| !n.is_empty())
        .collect()
}

/// The names a module or class body sets, going into its classes.
fn scope_names<'t>(scope: Node<'t>, prefix: &str, source: &str, out: &mut Names<'t>) {
    let mut statements = Vec::new();
    flatten(scope, source, 0, &mut statements);
    for (statement, _) in statements {
        let def = match statement.kind() {
            "decorated_definition" => statement.child_by_field_name("definition"),
            _ => Some(statement),
        };
        let Some(def) = def else { continue };
        let name = def.child_by_field_name("name");
        let name = name.map_or("", |n| &source[n.byte_range()]);
        let body = def.child_by_field_name("body");
        match (def.kind(), body) {
            ("expression_statement", _) => {
                let mut found = Names::new();
                assignments(def, source, &mut found);
                for (name, bound) in found {
                    out.entry(format!("{prefix}{name}"))
                        .or_default()
                        .extend(bound);
                }
            }
            ("class_definition", Some(body)) => {
                scope_names(body, &format!("{prefix}{name}::"), source, out);
            }
            ("function_definition", Some(body)) if name.to_lowercase().contains("setup") => {
                let mut found = Names::new();
                assignments(body, source, &mut found);
                for (name, bound) in found {
                    if let Some((_, name)) = name.split_once('.') {
                        out.entry(format!("{prefix}{name}"))
                            .or_default()
                            .extend(bound);
                    }
                }
            }
            ("function_definition", Some(body))
                if statement.kind() == "decorated_definition"
                    && decorators(def, source)
                        .iter()
                        .any(|d| d.contains("fixture")) =>
            {
                let entry = out.entry(format!("{prefix}{name}")).or_default();
                let given = |n: &Node| matches!(n.kind(), "return_statement" | "yield");
                let given = own_code(body).into_iter().filter(given);
                entry.extend(given.filter_map(|n| n.named_child(0)).map(whole));
            }
            _ => {}
        }
    }
}

fn whole(node: Node) -> Bound {
    Bound { node, column: None }
}

/// Every node in `node`, in source order, but not in the functions and classes inside it.
pub(crate) fn own_code(node: Node) -> Vec<Node> {
    let mut out = Vec::new();
    // One cursor instead of a list of children per node: every test function is read like this.
    let mut cursor = node.walk();
    loop {
        let n = cursor.node();
        let read = n.is_named() && n.kind() != "comment";
        if read {
            out.push(n);
        }
        let inner = matches!(
            n.kind(),
            "function_definition" | "class_definition" | "lambda"
        );
        if read && !inner && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return out;
            }
        }
    }
}

/// What the assignments and `for` loops in `node` bind: `x = 5`, `x, y = 5, 6`, `x += 1`,
/// `for x, y in [(1, 5)]`.
fn assignments<'t>(node: Node<'t>, source: &str, out: &mut Names<'t>) {
    let mut bind = |target: Node, bound: Bound<'t>| {
        let name = source[target.byte_range()].to_string();
        out.entry(name).or_default().push(bound);
    };
    for n in own_code(node) {
        // `if (x := 5):`
        if n.kind() == "named_expression"
            && let Some(name) = n.child_by_field_name("name")
            && let Some(value) = n.child_by_field_name("value")
        {
            bind(name, whole(value));
        }
        let (Some(left), Some(right)) = (
            n.child_by_field_name("left"),
            n.child_by_field_name("right"),
        ) else {
            continue;
        };
        let unpacked = matches!(
            left.kind(),
            "pattern_list" | "tuple_pattern" | "list_pattern"
        );
        match n.kind() {
            "assignment" | "augmented_assignment" if !unpacked => bind(left, whole(right)),
            "assignment" => {
                let (names, values) = (children(left), children(right));
                let each = matches!(right.kind(), "expression_list" | "tuple" | "list");
                let starred = names.iter().any(|n| n.kind() == "list_splat_pattern");
                let paired = each && !starred && names.len() == values.len();
                for (i, name) in names.into_iter().enumerate() {
                    // `_, expected = divmod(4, 5)`: all of it, since any part can be the value.
                    bind(name, whole(if paired { values[i] } else { right }));
                }
            }
            "for_statement" => {
                let names = match unpacked {
                    true => children(left),
                    false => vec![left],
                };
                for (at, name) in names.into_iter().enumerate() {
                    let alone = !unpacked;
                    let column = Some(Column { at, alone });
                    bind(
                        name,
                        Bound {
                            node: right,
                            column,
                        },
                    );
                }
            }
            _ => {}
        }
    }
}

/// The names an assertion compares with: either side of a comparison in an `assert`, or an
/// argument of an assertion call.
pub fn compared(assertion: Node, source: &str, out: &mut Vec<String>) {
    let mut add = |n: Node| {
        let n = unwrap(n);
        let name = &source[n.byte_range()];
        if matches!(n.kind(), "identifier" | "attribute") && !out.iter().any(|o| o == name) {
            out.push(name.to_string());
        }
    };
    if assertion.kind() == "assert_statement" {
        let condition = assertion.named_child(0);
        for n in condition.map(own_code).unwrap_or_default() {
            if n.kind() == "comparison_operator" {
                children(n).into_iter().for_each(&mut add);
            }
        }
    } else if let Some(arguments) = assertion.child_by_field_name("arguments") {
        for n in children(arguments) {
            add(n.child_by_field_name("value").unwrap_or(n));
        }
    }
}

pub(crate) fn value(node: Node, source: &str) -> Value {
    let mut text = String::new();
    let (mut literals, mut calls) = (false, false);
    // Unlike `children`, with the operators and brackets.
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        let part = &source[n.byte_range()];
        match n.kind() {
            "comment" => continue,
            "call" | "await" => calls = true,
            "integer" | "float" | "true" | "false" | "none" | "string" => literals = true,
            "list" | "tuple" | "dictionary" if n.named_child_count() == 0 => literals = true,
            _ => {}
        }
        if n.kind() == "string" {
            let quote = part.find(['"', '\'']).unwrap_or(0);
            let (prefix, quoted) = part.split_at(quote);
            // Python reads a line break in a source file as `\n`, also on Windows.
            let quoted = quoted.replace("\r\n", "\n");
            let triple = quoted.starts_with("\"\"\"") || quoted.starts_with("'''");
            let marks = if triple { 3 } else { 1 };
            let inner = quoted.get(marks..quoted.len().saturating_sub(marks));
            text.push_str(prefix);
            text.push('"');
            text.push_str(inner.unwrap_or_default());
            text.push('"');
            // An f-string's `{total()}` is a call.
            calls |= own_code(n).iter().any(|c| c.kind() == "call");
        } else if n.child_count() == 0 {
            // A trailing comma is only style.
            if matches!(part, "]" | "}" | ")") && text.ends_with(',') {
                text.pop();
            }
            let word = |c: char| c.is_alphanumeric() || c == '_';
            if text.ends_with(word) && part.starts_with(word) {
                text.push(' ');
            }
            text.push_str(part);
        } else {
            let mut cursor = n.walk();
            let parts: Vec<Node> = n.children(&mut cursor).collect();
            stack.extend(parts.into_iter().rev());
        }
    }
    Value {
        text,
        literal: literals && !calls,
        case: false,
    }
}
