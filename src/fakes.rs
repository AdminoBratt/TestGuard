//! What a Python function puts a fake in the place of: `total` after
//! `monkeypatch.setattr(pay, "total", ...)`, `@mock.patch("pay.total")` or `cart = Mock()`
//! (ADR 0052). Pure: syntax nodes in, names out.

use crate::expected::own_code;
use crate::python::{children, last, positional};
use tree_sitter::Node;

#[derive(Clone, PartialEq)]
pub enum Fake {
    /// `total` of `pay`: what it belongs to, as written, and its name.
    Attribute(String, String),
    /// A name of the function or module itself: `cart = Mock()`, a nested `def total()`.
    Name(String),
}

/// The fakes one function makes, or a class or module around tests.
#[derive(Default)]
pub struct Fakes {
    pub made: Vec<Fake>,
    /// The fixtures it uses: its parameters and `usefixtures("no_network")`.
    pub fixtures: Vec<String>,
    /// It returns or yields a fake.
    pub gives: bool,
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
                    match (left.kind(), split(left, source)) {
                        ("identifier", _) if fake => self.made.push(Fake::Name(text(left))),
                        // `pay.total = five`, but `self.pay = pay` only keeps it for later.
                        ("attribute", Some((owner, name)))
                            if fake || right.kind() == "identifier" && owner != "self" =>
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
                }
                _ => {}
            }
        }
    }

    /// `patch(...)`, `setattr(...)` and `usefixtures(...)`, whatever they are called on.
    fn call(&mut self, call: Node, source: &str) {
        let Some(callee) = call.child_by_field_name("function") else {
            return;
        };
        let callee = &source[callee.byte_range()];
        let name = last(callee);
        let object = callee.ends_with("patch.object");
        let multiple = callee.ends_with("patch.multiple");
        if !object && !multiple && !matches!(name, "patch" | "setattr" | "usefixtures") {
            return;
        }
        let args = positional(call);
        if name == "usefixtures" {
            self.fixtures
                .extend(args.iter().filter_map(|a| literal(*a, source)));
            return;
        }
        let keywords: Vec<&str> = call
            .child_by_field_name("arguments")
            .map_or(Vec::new(), children)
            .into_iter()
            .filter_map(|a| a.child_by_field_name("name"))
            .map(|n| &source[n.byte_range()])
            .collect();
        // A spy still calls the real thing.
        if keywords.contains(&"wraps") {
            return;
        }
        let Some(target) = args.first() else { return };
        let written = literal(*target, source);
        let owner = written
            .clone()
            .unwrap_or_else(|| source[target.byte_range()].to_string());
        // So does `patch.object(pay, "total", counted(pay.total))`.
        let real = match args.get(1).and_then(|name| literal(*name, source)) {
            Some(name) if written.is_none() => format!("{owner}.{name}"),
            _ => owner.clone(),
        };
        let given = args.iter().skip(1);
        if given
            .into_iter()
            .any(|a| source[a.byte_range()].contains(&real))
        {
            return;
        }
        if multiple {
            let made = keywords.iter().map(|k| (owner.clone(), k.to_string()));
            self.made.extend(made.map(|(o, k)| Fake::Attribute(o, k)));
        } else if let Some(name) = args.get(1).filter(|_| name != "patch") {
            // `setattr(pay, "total", ...)`; the 2nd argument of `setattr("pay.total", ...)` is
            // the fake.
            if written.is_none()
                && let Some(name) = literal(*name, source)
            {
                self.made.push(Fake::Attribute(owner, name));
                return;
            }
        }
        if !multiple
            && let Some((owner, name)) = written.as_deref().and_then(|w| w.rsplit_once('.'))
        {
            let fake = Fake::Attribute(owner.to_string(), name.to_string());
            self.made.push(fake);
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
fn literal(node: Node, source: &str) -> Option<String> {
    let parts = children(node);
    let mut inner = parts
        .iter()
        .filter(|p| !matches!(p.kind(), "string_start" | "string_end"));
    let text = inner.next().filter(|p| p.kind() == "string_content")?;
    let plain = node.kind() == "string" && inner.next().is_none();
    plain.then(|| source[text.byte_range()].to_string())
}
