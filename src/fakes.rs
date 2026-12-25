//! What a Python function puts a fake in the place of: `total` after
//! `monkeypatch.setattr(pay, "total", ...)`, `@mock.patch("pay.total")` or `cart = Mock()`
//! (ADR 0052). Pure: syntax nodes in, names out.

use crate::expected::own_code;
use crate::python::{children, last, mentions, positional};
use tree_sitter::Node;

#[derive(Clone, PartialEq)]
pub enum Fake {
    /// `total` of `pay`: what it belongs to, as written, and its name.
    Attribute(String, String),
    /// A name of the function or module itself: `cart = Mock()`, a nested `def total()`.
    Name(String),
}

/// The fakes one function makes, or a class or module around tests.
#[derive(Clone, Default, PartialEq)]
pub struct Fakes {
    pub made: Vec<Fake>,
    /// The fixtures it uses: its parameters, `usefixtures("no_network")` and `getfixturevalue(...)`.
    pub fixtures: Vec<String>,
    /// It returns or yields a fake.
    pub gives: bool,
    /// The variables it returns or yields: `cart` after `cart.total = lambda: 5` is half a fake.
    pub given: Vec<String>,
    /// What it keeps under another name and calls by it: `pay.total` after `real = pay.total`.
    kept: Vec<String>,
    /// The classes defined in it, each with one of its bases.
    pub classes: Vec<(String, String)>,
}

/// Those of a function (or lambda) with this body, with its decorators.
pub fn of_function(body: Node, source: &str) -> Fakes {
    let mut out = Fakes::default();
    let Some(def) = body.parent() else {
        return out;
    };
    if let Some(parameters) = def.child_by_field_name("parameters") {
        for p in children(parameters) {
            let name = match p.kind() {
                "identifier" => Some(p),
                "typed_parameter" => p.named_child(0),
                _ => None,
            };
            let name = name.map(|n| &source[n.byte_range()]);
            let name = name.filter(|n| !matches!(*n, "self" | "cls" | "monkeypatch"));
            out.fixtures.extend(name.map(str::to_string));
        }
    }
    out.decorators(def, source);
    out.read(body, source);
    out
}

impl Fakes {
    /// Adds what the decorators of a function or class fake.
    pub fn decorators(&mut self, def: Node, source: &str) {
        if let Some(wrapper) = def.parent().filter(|p| p.kind() == "decorated_definition") {
            for decorator in children(wrapper).iter().filter(|c| c.kind() == "decorator") {
                self.read(*decorator, source);
            }
        }
    }

    /// Adds what the code in `node` fakes, but not in the functions and classes inside it.
    pub fn read(&mut self, node: Node, source: &str) {
        let text = |n: Node| source[n.byte_range()].to_string();
        for n in own_code(node) {
            match n.kind() {
                "call" => self.call(n, source),
                "assignment" => {
                    let (Some(left), Some(right)) = (
                        n.child_by_field_name("left"),
                        n.child_by_field_name("right"),
                    ) else {
                        continue;
                    };
                    let fake = self.is_fake(right, source);
                    if left.kind() == "identifier" && right.kind() == "attribute" {
                        let code = &source[node.byte_range()];
                        let name = text(left);
                        let mut uses = mentions(code, &name).into_iter();
                        if uses.any(|at| code[at + name.len()..].starts_with('(')) {
                            self.kept.push(text(right));
                        }
                    }
                    match (left.kind(), split(left, source)) {
                        ("identifier", _) if fake => self.made.push(Fake::Name(text(left))),
                        // `pay.total = five`, but `self.pay = pay` only keeps it for later.
                        ("attribute", Some((owner, name)))
                            if (fake || right.kind() == "identifier" && owner != "self")
                                && !self.still_runs(&text(left)) =>
                        {
                            self.made.push(Fake::Attribute(owner, name));
                        }
                        _ => {}
                    }
                }
                "function_definition" | "class_definition" if n.id() != node.id() => {
                    let name = n.child_by_field_name("name").map_or(String::new(), text);
                    if let Some(bases) = n.child_by_field_name("superclasses") {
                        let bases = children(bases).into_iter();
                        self.classes.extend(bases.map(|b| (name.clone(), text(b))));
                    }
                    self.made.push(Fake::Name(name));
                }
                "return_statement" | "yield" => {
                    let given = n.named_child(0);
                    self.gives |= given.is_some_and(|g| self.is_fake(g, source));
                    let variable = given.filter(|g| g.kind() == "identifier");
                    self.given.extend(variable.map(text));
                }
                _ => {}
            }
        }
    }

    /// Whether `real` is kept and called, so what replaces it is taken for a spy around it.
    fn still_runs(&self, real: &str) -> bool {
        self.kept.iter().any(|kept| kept == real)
    }

    /// `patch(...)`, `setattr(...)`, `usefixtures(...)` and `getfixturevalue(...)`, whatever they are called on.
    fn call(&mut self, call: Node, source: &str) {
        let Some(callee) = call.child_by_field_name("function") else {
            return;
        };
        let callee = &source[callee.byte_range()];
        let name = last(callee);
        let object = callee.ends_with("patch.object");
        let multiple = callee.ends_with("patch.multiple");
        if !object
            && !multiple
            && !matches!(
                name,
                "patch" | "setattr" | "usefixtures" | "getfixturevalue"
            )
        {
            return;
        }
        let args = positional(call);
        if matches!(name, "usefixtures" | "getfixturevalue") {
            self.fixtures
                .extend(args.iter().filter_map(|a| literal(*a, source)));
            return;
        }
        let keywords: Vec<(&str, Node)> = call
            .child_by_field_name("arguments")
            .map_or(Vec::new(), children)
            .into_iter()
            .filter_map(|a| {
                let name = a.child_by_field_name("name")?;
                Some((&source[name.byte_range()], a.child_by_field_name("value")?))
            })
            .collect();
        // A spy still calls the real thing.
        if keywords.iter().any(|(k, _)| *k == "wraps") {
            return;
        }
        let argument = |at: usize, names: &[&str]| {
            let keyword = keywords.iter().find(|(k, _)| names.contains(k));
            args.get(at).copied().or(keyword.map(|(_, value)| *value))
        };
        let Some(target) = argument(0, &["target"]) else {
            return;
        };
        let path = literal(target, source);
        if multiple {
            let owner = path.unwrap_or_else(|| source[target.byte_range()].to_string());
            let made = keywords.iter().filter(|(k, _)| *k != "target");
            let made = made.map(|(k, _)| Fake::Attribute(owner.clone(), k.to_string()));
            self.made.extend(made);
            return;
        }
        let (owner, name) = match (path, argument(1, &["name", "attribute"])) {
            // `setattr("pay.total", ...)`, whose 2nd argument is the fake.
            (Some(path), _) => match path.rsplit_once('.') {
                Some((owner, name)) => (owner.to_string(), name.to_string()),
                None => return,
            },
            (None, Some(attribute)) if name != "patch" => match literal(attribute, source) {
                Some(name) => (source[target.byte_range()].to_string(), name),
                None => return,
            },
            _ => return,
        };
        // So does `patch.object(pay, "total", counted(pay.total))`.
        let real = format!("{owner}.{name}");
        let given = args.iter().skip(1).chain(keywords.iter().map(|(_, v)| v));
        let mut given = given.filter(|a| a.id() != target.id());
        if !given.any(|a| source[a.byte_range()].contains(&real)) && !self.still_runs(&real) {
            self.made.push(Fake::Attribute(owner, name));
        }
    }

    /// Whether a value stands in for something real: a lambda, a mock, or anything called one.
    fn is_fake(&self, value: Node, source: &str) -> bool {
        let named = |n: Node| {
            let name = last(&source[n.byte_range()]).to_lowercase();
            ["mock", "fake", "stub", "create_autospec", "simplenamespace"]
                .iter()
                .any(|word| name.contains(word))
        };
        match value.kind() {
            "lambda" => true,
            "identifier" => {
                let name = &source[value.byte_range()];
                named(value) || self.made.contains(&Fake::Name(name.to_string()))
            }
            "call" => {
                let spies = children(value)
                    .last()
                    .is_some_and(|a| source[a.byte_range()].contains("wraps="));
                !spies && value.child_by_field_name("function").is_some_and(named)
            }
            _ => false,
        }
    }
}

/// `pay` and `total` from `pay.total`.
fn split(attribute: Node, source: &str) -> Option<(String, String)> {
    let text = |field| {
        let part = attribute.child_by_field_name(field)?;
        Some(source[part.byte_range()].to_string())
    };
    Some((text("object")?, text("attribute")?))
}

/// The text of a plain string.
pub(crate) fn literal(node: Node, source: &str) -> Option<String> {
    let parts = children(node);
    let mut inner = parts
        .iter()
        .filter(|p| !matches!(p.kind(), "string_start" | "string_end"));
    let text = inner.next().filter(|p| p.kind() == "string_content")?;
    let plain = node.kind() == "string" && inner.next().is_none();
    plain.then(|| source[text.byte_range()].to_string())
}
