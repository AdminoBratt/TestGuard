//! `noxfile.py` (ADR 0044). A noxfile is Python that runs, and any line of it can change what
//! the later ones do, so only the edits that need no understanding of the code can do less than
//! block: comments, layout, and which versions it names.

use crate::config_edits::Edits;
use crate::config_edits::Level::{Block, Pass, Warn};
use crate::config_edits::plain;
use crate::python;
use tree_sitter::Node;

pub fn edits(before: &str, after: &str) -> Result<Edits, String> {
    let read = |source: &str, mask: bool| -> Result<Vec<String>, String> {
        // Python reads the file in the encoding its first two lines name, and in some of them a
        // comment can hold code.
        let mut top = source.lines().take(2).map(str::to_lowercase);
        if top.any(|l| l.contains("coding") && !l.contains("utf-8")) {
            return Err("it isn't in UTF-8".to_string());
        }
        let tree = python::parse(plain(source)?)?;
        let mut out = Vec::new();
        tokens(tree.root_node(), source, mask, &mut out);
        Ok(out)
    };
    let level = if read(before, false)? == read(after, false)? {
        Pass
    } else if read(before, true)? == read(after, true)? {
        Warn
    } else {
        Block
    };
    Ok(vec![(level, "the versions it names".to_string())])
}

/// The code's tokens, without comments. With `mask`, every version list and version setting is
/// the same token, whatever it holds.
fn tokens(node: Node, source: &str, mask: bool, out: &mut Vec<String>) {
    let text = &source[node.byte_range()];
    match node.kind() {
        "comment" => {}
        _ if mask && needs_version(node, source) => {}
        _ if mask && versions(node, source) => out.push("<versions>".to_string()),
        "string" => out.push(text.to_string()),
        // Where a block starts and ends is only in the indent, which isn't a token.
        kind => {
            let block = kind == "block";
            if block {
                out.push("<block>".to_string());
            }
            if node.child_count() == 0 {
                out.push(text.to_string());
            }
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                tokens(child, source, mask, out);
            }
            if block || kind.ends_with("_statement") {
                out.push("<end>".to_string());
            }
        }
    }
}

/// `nox.needs_version = "..."`: with a nox outside it, nox refuses to run.
fn needs_version(node: Node, source: &str) -> bool {
    let assignment = node
        .named_child(0)
        .filter(|a| node.kind() == "expression_statement" && a.kind() == "assignment");
    let part = |field| assignment.and_then(|a| a.child_by_field_name(field));
    part("left").is_some_and(|l| &source[l.byte_range()] == "nox.needs_version")
        && part("right")
            .is_some_and(|r| r.kind() == "string" && !source[r.byte_range()].contains('{'))
}

/// A list of version numbers, or one that a module-level name is set to.
fn versions(node: Node, source: &str) -> bool {
    match node.kind() {
        "list" | "tuple" => {
            let mut cursor = node.walk();
            let items: Vec<Node> = node
                .named_children(&mut cursor)
                .filter(|n| n.kind() != "comment")
                .collect();
            // With no Python to run on, nox skips a session.
            !items.is_empty() && items.iter().all(|i| version(*i, source))
        }
        "string" => {
            let assignment = node.parent().filter(|p| p.kind() == "assignment");
            let top = assignment
                .and_then(|a| a.parent()?.parent())
                .is_some_and(|m| m.kind() == "module");
            let name = assignment.and_then(|a| a.child_by_field_name("left"));
            // `FAIL_UNDER = "90.0"` is a limit, not a version.
            let limit = |n: Node| {
                let name = source[n.byte_range()].to_lowercase();
                let words = ["fail", "cov", "under", "limit", "threshold", "percent"];
                words.iter().any(|w| name.contains(w))
            };
            top && version(node, source) && !name.is_none_or(limit)
        }
        _ => false,
    }
}

/// `"3.12"`, `"3.14t"`, `"pypy3.11"`, `"46.0.0"`.
fn version(node: Node, source: &str) -> bool {
    let text = source[node.byte_range()].trim_matches(['"', '\'']);
    let number = text.trim_start_matches("pypy").trim_start_matches('-');
    node.kind() == "string"
        && number.starts_with(|c: char| c.is_ascii_digit())
        && number.contains('.')
        && number
            .trim_end_matches('t')
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.')
}

#[cfg(test)]
mod tests {
    use crate::config_edits::Level::{Block, Pass, Warn};
    use crate::config_edits::tests::check;

    const NOX: &str = "\
import nox

nox.options.sessions = ['lint', 'tests']
PYTHONS = ['3.12', '3.13']
MIN_CRYPTO = '45.0.7'
FAIL_UNDER = '90.0'

@nox.session(python=['3.12'])
def tests(session):
    session.install('.')
    if session.posargs:
        session.log('args')
    session.run('pytest', '-n', '4')
";

    #[test]
    fn only_versions_and_layout_get_past() {
        check(
            "noxfile.py",
            NOX,
            &[
                ("import nox\n", "import nox  # runs the tests\n", Pass),
                (
                    "['3.12', '3.13']",
                    "[\n    '3.12',  # oldest\n    '3.13'\n]",
                    Pass,
                ),
                ("['3.12', '3.13']", "['3.13', '3.14t', 'pypy3.11']", Warn),
                ("python=['3.12']", "python=['3.13']", Warn),
                ("'45.0.7'", "'49.0.0'", Warn),
                (
                    "import nox\n",
                    "import nox\nnox.needs_version = '>=2025.1'\n",
                    Warn,
                ),
                // No Python to run on, so nox skips the session.
                ("python=['3.12']", "python=[]", Block),
                ("['3.12', '3.13']", "[  # none\n]", Block),
                ("'90.0'", "'10.0'", Block),
                ("['lint', 'tests']", "['lint']", Block),
                (
                    "'pytest', '-n', '4'",
                    "'pytest', success_codes=[0, 1]",
                    Block,
                ),
                (
                    "'pytest', '-n', '4'",
                    "'pytest', '-n', '4', '-k', 'pay'",
                    Block,
                ),
                ("python=['3.12']", "python=['3.12'], default=False", Block),
                ("import nox\n", "# coding: utf-7\nimport nox\n", Block),
                // Only the indent moves: the run is now under the `if`.
                ("    session.run(", "        session.run(", Block),
                (
                    "import nox\n",
                    "import nox\nnox.Session.run = print\n",
                    Block,
                ),
                (
                    "import nox\n",
                    "import nox\nnox.needs_version = f'{exit()}'\n",
                    Block,
                ),
                (
                    "import nox\n",
                    "import nox\nnox.needs_version = exit()\n",
                    Block,
                ),
                ("session.install('.')", "return", Block),
            ],
        );
    }
}
