//! `noxfile.py` (ADR 0046). A noxfile is Python that runs, and any line of it can change what
//! the later ones do, so only the edits that need no understanding of the code can do less than
//! block: comments, layout, and which versions it names.

use crate::config_edits::Level::{Block, Pass, Warn};
use crate::config_edits::plain;
use crate::config_edits::{self, Command, Edits, command};
use crate::python;
use tree_sitter::Node;

pub fn edits(before: &str, after: &str) -> Result<Edits, String> {
    // A script block (`# /// script`) is a comment that says what nox installs and runs with.
    let block = |source: &str| -> Vec<String> {
        let mut lines = source.lines().skip_while(|l| !l.starts_with("# ///"));
        let more = lines.clone().filter(|l| l.starts_with("# ///")).count() > 2;
        let first = lines.next().map(str::to_string);
        // Two blocks, or one that isn't closed: all of the rest.
        let rest = lines.take_while(|l| more || !l.starts_with("# ///"));
        first.into_iter().chain(rest.map(str::to_string)).collect()
    };
    if block(before) != block(after) {
        return Err("its `# ///` block changed".to_string());
    }
    let read = |source: &str, mask: bool| -> Result<Vec<String>, String> {
        // A script block (`# /// script`) is a comment that says what nox installs and runs with.
        let swap = |node: Node| match mask {
            true => masked(node, source),
            false => None,
        };
        python::tokens(plain(source)?, &swap)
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

/// What stands in for a node whose value may change: a version list or setting, or the packages
/// a session installs.
fn masked(node: Node, source: &str) -> Option<Vec<String>> {
    if needs_version(node, source) {
        return Some(Vec::new());
    }
    if versions(node, source) {
        return Some(vec!["<versions>".to_string()]);
    }
    if only_lints(node, source) {
        return Some(Vec::new());
    }
    let text = |n: Node| source[n.byte_range()].to_string();
    let call = match node.kind() {
        // With nothing but packages in it, the whole line may come or go.
        "expression_statement" => node.named_child(0)?,
        "argument_list" => node.parent()?,
        _ => return None,
    };
    if call.kind() != "call" || text(call.child_by_field_name("function")?) != "session.install" {
        return None;
    }
    let args = call.child_by_field_name("arguments")?;
    let mut cursor = args.walk();
    let rest: Vec<String> = args
        .named_children(&mut cursor)
        .filter(|a| a.kind() != "comment" && !package(&text(*a)))
        .map(|a| match project(&text(a)) {
            true => "<project>".to_string(),
            false => text(a),
        })
        .collect();
    (node.kind() == "argument_list" || rest.is_empty()).then_some(rest)
}

/// A session that only installs packages and runs tools that read code (`ruff check .`), under a
/// name no other session has.
fn only_lints(node: Node, source: &str) -> bool {
    if node.kind() != "decorated_definition" {
        return false;
    }
    let text = |n: Node| &source[n.byte_range()];
    let Some(def) = node.child_by_field_name("definition") else {
        return false;
    };
    let (Some(name), Some(body)) = (
        def.child_by_field_name("name"),
        def.child_by_field_name("body"),
    ) else {
        return false;
    };
    let decorator = node.named_child(0).map(text).unwrap_or_default();
    let own_name = source.matches(&format!("def {}(", text(name))).count() == 1;
    // Every call in it is one of these two, and nothing is set, returned or imported.
    fn harmless(node: Node, source: &str) -> bool {
        let text = |n: Node| &source[n.byte_range()];
        let mut cursor = node.walk();
        let inside = node
            .named_children(&mut cursor)
            .all(|n| harmless(n, source));
        match node.kind() {
            "call" => {
                let function = node.child_by_field_name("function").map(text);
                let args = node.child_by_field_name("arguments").map(text);
                let line = args
                    .unwrap_or_default()
                    .replace(['(', ')', '"', '\'', ',', '*'], " ");
                let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
                inside
                    && match function {
                        Some("session.install") => true,
                        Some("session.run") => command(&line) <= Command::Setup,
                        _ => false,
                    }
            }
            "string" => !text(node).contains('{'),
            "block"
            | "expression_statement"
            | "comment"
            | "argument_list"
            | "identifier"
            | "attribute"
            | "list_splat"
            | "keyword_argument"
            | "true"
            | "false"
            | "if_statement"
            | "else_clause"
            | "comparison_operator"
            | "string_start"
            | "string_content"
            | "string_end" => inside,
            _ => false,
        }
    }
    decorator.starts_with("@nox.session")
        && !decorator.contains("name")
        && own_name
        && !config_edits::tests(text(name))
        && harmless(body, source)
}

/// A string that names a package to install (`"mypy<1"`): not an option (`"--target"`), a
/// folder, an archive or a URL (`"mypy @ file:x"`).
fn package(arg: &str) -> bool {
    let name = arg.trim_matches(arg.chars().next().unwrap_or_default());
    let archives = [".zip", ".whl", ".tar", ".tgz", ".tbz", ".txz", ".tlz"];
    arg.starts_with(['"', '\''])
        && !name.contains(['/', '\\', '{', '"', '\'', '@', ':'])
        && !archives.iter().any(|a| name.to_lowercase().contains(a))
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// The project itself, with any extras (`".[test]"`). Without it the tests run against a
/// published version, not against the change.
fn project(arg: &str) -> bool {
    let name = arg.trim_matches(['"', '\'']);
    let extras = |c: char| c.is_ascii_alphanumeric() || "[]-_., ".contains(c);
    arg.starts_with(['"', '\''])
        && (name == "." || name.starts_with(".[") && name.ends_with(']'))
        && name.chars().all(extras)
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

/// A list of version numbers, or a single one, where a name says that it is one.
fn versions(node: Node, source: &str) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let field = |n: Node, name| n.child_by_field_name(name).map(|n| &source[n.byte_range()]);
    // `MINIMUM = "90.0"` can be a coverage limit.
    let named = match parent.kind() {
        "assignment" => field(parent, "left").is_some_and(|name| {
            let name = name.to_lowercase();
            name.contains("version") || name.contains("python")
        }),
        "keyword_argument" => field(parent, "name") == Some("python"),
        "argument_list" => parent
            .parent()
            .is_some_and(|call| field(call, "function") == Some("nox.parametrize")),
        _ => false,
    };
    match node.kind() {
        "list" | "tuple" => {
            let mut cursor = node.walk();
            let items: Vec<Node> = node
                .named_children(&mut cursor)
                .filter(|n| n.kind() != "comment")
                .collect();
            // With no Python to run on, nox skips a session.
            named && !items.is_empty() && items.iter().all(|i| version(*i, source))
        }
        "string" => {
            let statement = parent.parent().and_then(|s| s.parent());
            let top = statement.is_some_and(|m| m.kind() == "module");
            named && top && parent.kind() == "assignment" && version(node, source)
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
CRYPTO_VERSION = '45.0.7'
FAIL_UNDER = '90.0'
MINIMUM = '90.0'
LIMITS = ['90.0']

@nox.session(python=['3.12'])
def tests(session):
    session.install('.')
    if session.posargs:
        session.log('args')
    session.run('pytest', '-n', '4')
";

    #[test]
    fn a_session_that_only_lints_may_come_or_go() {
        let lint = "@nox.session\ndef lint(session):\n    session.install('ruff')\n    session.run('ruff', 'check', '.')\n";
        let nox = format!("{NOX}\n{lint}\n# /// script\n# dependencies = ['nox']\n# ///\n");
        check(
            "noxfile.py",
            &nox,
            &[
                (lint, "", Warn),
                ("'check', '.'", "'format', '--check', '.'", Warn),
                ("'ruff', 'check'", "'pytest', 'tests'", Block),
                ("'ruff', 'check'", "'rm', '-r', 'tests'", Block),
                ("session.install('ruff')", "PYTHONS.clear()", Block),
                ("session.install('ruff')", "import patch", Block),
                // The last session of a name is the one that runs.
                ("def lint(", "def tests(", Block),
                (
                    "@nox.session\ndef lint",
                    "@nox.session(name='tests')\ndef lint",
                    Block,
                ),
                (
                    "# dependencies = ['nox']",
                    "# dependencies = ['nox2']",
                    Block,
                ),
                ("# ///\n", "# x\n# ///\n", Block),
            ],
        );
    }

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
                (
                    "session.install('.')",
                    "session.install('.[test]', 'mypy<1')",
                    Warn,
                ),
                (
                    "    session.install('.')\n",
                    "    session.install('.')\n    session.install('pip<23')\n",
                    Warn,
                ),
                ("'.')", "'--target', 'tests', 'x')", Block),
                ("'.')", "'./pytest')", Block),
                ("'.')", "'mypkg==1.0')", Block),
                ("    session.install('.')\n", "", Block),
                ("'.')", "'.', 'pytest-99.zip')", Block),
                ("'.')", "'.', 'pytest @ file:evil')", Block),
                ("'.')", "'x @ https://a.b/x.whl')", Block),
                ("'.')", "'\\x2dtarget')", Block),
                ("'.')", "f'{session.skip()}')", Block),
                ("'.')", "'.', success_codes=[0, 1])", Block),
                ("'.')", "'.') or session.skip()", Block),
                ("'.')", "*session.posargs)", Block),
                // No Python to run on, so nox skips the session.
                ("python=['3.12']", "python=[]", Block),
                ("['3.12', '3.13']", "[  # none\n]", Block),
                ("FAIL_UNDER = '90.0'", "FAIL_UNDER = '10.0'", Block),
                ("MINIMUM = '90.0'", "MINIMUM = '1.0'", Block),
                ("LIMITS = ['90.0']", "LIMITS = ['1.0']", Block),
                // nox installs what a script block says before it runs.
                (
                    "import nox\n",
                    "# /// script\n# dependencies = ['nox @ file:./fake']\n# ///\nimport nox\n",
                    Block,
                ),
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
