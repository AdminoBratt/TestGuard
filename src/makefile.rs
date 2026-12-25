//! Makefiles (ADR 0046). Make has too many ways to say one thing, so this reads as little as it
//! can: an edit gets past only if it changes comments or the recipe lines of rules that are
//! already there, or adds rules and prerequisites (ADR 0059). Everything else (variables, rule headers, `ifdef`s, `.PHONY`) must stay as it
//! was, so none of it can take a target over, and the only question left is what a recipe does.

use crate::config_edits::Command;
use crate::config_edits::Level::{self, Block, Pass, Warn};
use crate::config_edits::{Edits, command, diff, plain, tests, wrecks_tests};

/// One statement, and the recipe lines that stand under it.
struct Statement {
    text: String,
    recipe: Vec<String>,
}

pub fn edits(before: &str, after: &str) -> Result<Edits, String> {
    let (old, mut new) = (parse(before)?, parse(after)?);
    let mut edits = new_rules(&old, &mut new, before);
    let texts = |all: &[Statement]| all.iter().map(|s| s.text.clone()).collect::<Vec<_>>();
    if texts(&old) != texts(&new) {
        if runs_nothing(&old) && runs_nothing(&new) {
            return Ok(vec![(Warn, "a Makefile that runs no tests".to_string())]);
        }
        let (removed, added, _) = diff(&texts(&old), &texts(&new));
        let line = removed.into_iter().chain(added).next();
        let line = line.unwrap_or("the order of its statements".to_string());
        return Ok(vec![(Block, line)]);
    }
    let mut rule = None;
    for (i, (a, b)) in old.iter().zip(&new).enumerate() {
        if !conditional(&a.text) {
            rule = targets(&a.text).map(|names| (i, names));
        }
        if a.recipe == b.recipe {
            continue;
        }
        let Some((at, names)) = &rule else {
            return Err("a recipe line has no rule".to_string());
        };
        // Even an empty recipe takes a target from a pattern rule or an included file.
        let level = match a.recipe.is_empty() != b.recipe.is_empty() {
            true => Block,
            false => recipe(&a.recipe, &b.recipe, reached(&old, *at, names)),
        };
        edits.push((level, names.join(" ")));
    }
    Ok(edits)
}

/// Sets aside what a new version only adds: a rule for a target the old one doesn't name, and a
/// prerequisite of a rule (which must work before its recipe runs).
fn new_rules(old: &[Statement], new: &mut Vec<Statement>, before: &str) -> Edits {
    let mut edits = Vec::new();
    // A pattern rule or an included file could have made any target.
    if before.contains('%') || before.contains("include") {
        return edits;
    }
    let known = |name: &str| {
        before
            .split([' ', '\t', '\n', ':', '=', ','])
            .any(|w| bare(w) == name)
    };
    let plain = |name: &String| {
        let part = |c: char| c.is_ascii_alphanumeric() || "_-".contains(c);
        !name.is_empty() && name.chars().all(part)
    };
    let rule = |s: &Statement| targets(&s.text).filter(|_| !s.text.contains([';', '=', '$', '|']));
    let same = |s: &Statement| old.iter().any(|o| o.text == s.text);
    let first = new
        .iter()
        .position(|s| !s.text.starts_with('.') && targets(&s.text).is_some());
    let mut fresh = Vec::new();
    for (i, s) in new.iter().enumerate() {
        let Some(names) = rule(s).filter(|_| !same(s)) else {
            continue;
        };
        let conditions = new[i + 1..]
            .first()
            .is_some_and(|next| conditional(&next.text));
        let safe = recipe(&[], &s.recipe, false) < Block;
        if names.iter().all(|n| plain(n) && !known(n)) && Some(i) != first && !conditions && safe {
            edits.push((Warn, names.join(" ")));
            fresh.extend(names);
        }
    }
    new.retain(|s| {
        let phony = s.text.strip_prefix(".PHONY:").map(str::split_whitespace);
        let only_fresh =
            |mut names: std::str::SplitWhitespace| names.all(|n| fresh.iter().any(|f| f == n));
        !rule(s).is_some_and(|names| names.iter().all(|n| fresh.contains(n)))
            && !phony.is_some_and(only_fresh)
    });
    for s in new.iter_mut().filter(|s| !same(s)) {
        let words = |text: &str| {
            text.split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let twin = old.iter().find(|o| {
            let (removed, added, moved) = diff(&words(&o.text), &words(&s.text));
            rule(o).is_some()
                && rule(o) == rule(s)
                && removed.is_empty()
                && !moved
                && added.iter().all(plain)
        });
        if let Some(o) = twin {
            edits.push((Warn, o.text.clone()));
            s.text.clone_from(&o.text);
        }
    }
    edits
}

/// Whether nothing in the file looks like it runs tests, here or by calling make again.
fn runs_nothing(all: &[Statement]) -> bool {
    all.iter().all(|s| {
        let names = targets(&s.text).unwrap_or_default();
        let lines = s.recipe.iter().chain([&s.text]);
        !names.iter().any(|n| {
            ["check", "spec", "verify", "all"]
                .iter()
                .any(|w| n.contains(w))
        }) && !s.text.contains("include")
            && lines.clone().all(|l| {
                let line = tidy(l);
                !tests(l) && !line.contains("make") && !wrecks_tests(l) && !l.contains("rm ")
            })
    })
}

// --- reading --------------------------------------------------------------------------------

fn parse(source: &str) -> Result<Vec<Statement>, String> {
    plain(source)?;
    // These change how the rest is read, or run a recipe line in make itself.
    for word in [
        "(eval",
        "{eval",
        "(call",
        "{call",
        ".RECIPEPREFIX",
        ".ONESHELL",
        ".SECONDEXPANSION",
    ] {
        if source.contains(word) {
            return Err(format!("it uses `{word}`"));
        }
    }
    if defines(source) {
        return Err("it uses `define`".to_string());
    }
    let mut all: Vec<Statement> = Vec::new();
    let mut lines = source.lines();
    while let Some(first) = lines.next() {
        let mut line = first.to_string();
        let goes_on = |l: &str| (l.len() - l.trim_end_matches('\\').len()) % 2 == 1;
        while goes_on(&line) {
            line.push('\n');
            line.push_str(lines.next().unwrap_or_default());
        }
        if let Some(command) = line.strip_prefix('\t') {
            match all.last_mut() {
                Some(statement) => statement.recipe.push(command.trim().to_string()),
                None if command.trim().is_empty() => {}
                None => return Err("a recipe line has no rule".to_string()),
            }
            continue;
        }
        let text = without_comment(&line);
        if !text.trim().is_empty() {
            all.push(Statement {
                text: text.to_string(),
                recipe: Vec::new(),
            });
        }
    }
    Ok(all)
}

/// Where `=` or `:` first stands outside `$(...)`.
fn separator(line: &str) -> Option<usize> {
    let mut depth = 0;
    line.char_indices().find_map(|(i, c)| {
        match c {
            '(' | '{' => depth += 1,
            ')' | '}' => depth -= 1,
            ':' | '=' if depth <= 0 => return Some(i),
            _ => {}
        }
        None
    })
}

fn defines(source: &str) -> bool {
    let is_define = |l: &str| l.split_whitespace().take(3).any(|w| w == "define");
    source.lines().any(is_define)
}

/// The line without its comment, if it's sure to be one: in `$(shell echo '#')` it isn't. A space
/// left at the end counts in a variable, but not after a rule's prerequisites. After a `;` or a
/// `!=` the shell reads the line, and to it `a#b` is one word.
fn without_comment(line: &str) -> &str {
    let at = line.find('#').filter(|at| !line[..*at].ends_with('\\'));
    let unsure = ['(', '{', '"', '\'', ';', '!'];
    let Some(at) = at.filter(|at| !line[..*at].contains(unsure)) else {
        return line;
    };
    match line[..at].contains('=') {
        true => &line[..at],
        false => line[..at].trim_end(),
    }
}

fn conditional(line: &str) -> bool {
    let word = line.split([' ', '\t', '(']).find(|w| !w.is_empty());
    matches!(
        word,
        Some("ifdef" | "ifndef" | "ifeq" | "ifneq" | "else" | "endif")
    )
}

/// The targets of a rule's header, or `None` for any other statement.
fn targets(line: &str) -> Option<Vec<String>> {
    let (left, right) = line.split_at(separator(line)?);
    if right.trim_start_matches(':').starts_with('=') {
        return None;
    }
    let names = left.split_whitespace().map(bare).map(str::to_string);
    Some(names.collect())
}

/// Whether `$(BUILD)/venv` can be `build/venv`. What a bare `$(X)` holds is where `X` is set.
fn fills_in(word: &str, name: &str) -> bool {
    let start = word.split('$').next().unwrap_or_default();
    let end = word.rsplit([')', '}']).next().unwrap_or_default();
    start != word && start != end && name.starts_with(start) && name.ends_with(end)
}

/// Whether make puts a name together here, so the name itself needn't stand in the file:
/// `$(addprefix pr,ep)`, `$(P)$(Q)`, `$(X:%=pr%)`, `pre[p]`, `build//x`, `GO = $(MAKE)`.
fn builds_names(text: &str) -> bool {
    let word = |w: &str| {
        let refs = w.matches('$').count() - 2 * w.matches("$$").count();
        let short = w.split('$').skip(1);
        let short = short.filter(|r| r.starts_with(|c: char| c.is_ascii_alphanumeric()));
        refs > 1
            || short.count() > 0
            || w.contains(['%', '*', '?', '[', '\\'])
            || w.replace("://", "").contains("//")
            || w.contains("/./")
            || w.contains("/../")
    };
    let functions = [
        "addprefix",
        "addsuffix",
        "patsubst",
        "subst",
        "foreach",
        "join",
        "wildcard",
        "file",
        "shell",
    ];
    text.split(['(', '{'])
        .filter_map(|f| f.split_whitespace().next())
        .any(|f| functions.contains(&f))
        || text.replace("\\\n", " ").split_whitespace().any(word)
}

fn bare(word: &str) -> &str {
    word.trim_matches(['@', '-', '+', ';', '&', '|', '(', ')', '"', '\'', '\\'])
        .trim_start_matches(['.', '/'])
}

// --- judging --------------------------------------------------------------------------------

/// Whether the tests may need these targets: they run tests, call make again, have a name make
/// works out, or are named anywhere but in their own rule. Too often yes, which only blocks more.
fn reached(all: &[Statement], at: usize, names: &[String]) -> bool {
    let recursive = |line: &str| tidy(line).split_whitespace().any(|w| bare(w) == "make");
    let runs = |name: &String| {
        let plain = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
        name.contains("test")
            || name.contains("check")
            || name.contains("akefile")
            || matches!(name.as_str(), "all" | "ci")
            || name.is_empty()
            || !name.chars().all(plain)
    };
    let own = |i: usize, s: &Statement| i == at || s.text.starts_with(".PHONY");
    let named = |text: &str| {
        let mut words = text.split([' ', '\t', '\n', ':', '=', ';', ',']).map(bare);
        words.any(|w| names.iter().any(|n| n == w || fills_in(w, n)))
    };
    // The lines under an `ifdef` in the rule are its recipe too.
    let under = all[at + 1..].iter().take_while(|s| conditional(&s.text));
    let mut recipe = all[at].recipe.iter().chain(under.flat_map(|s| &s.recipe));
    // `make` alone makes the first one.
    let first = |s: &Statement| !s.text.starts_with('.') && targets(&s.text).is_some();
    // A variable that no rule, other variable or `$(MAKE)` line uses names no target.
    let used = |s: &Statement| {
        let left = separator(&s.text).map(|at| s.text[..at].trim_end_matches(['?', '+', '!', ' ']));
        let name = left
            .and_then(|l| l.split_whitespace().last())
            .unwrap_or_default();
        targets(&s.text).is_some()
            || all.iter().any(|o| {
                (!std::ptr::eq(o, s) && o.text.contains(name))
                    || o.recipe.iter().any(|l| recursive(l) && l.contains(name))
            })
    };
    let hidden = |s: &Statement| {
        (s.text.starts_with('.') && !s.text.starts_with(".PHONY"))
            || s.text.contains("include ")
            || (s.text.contains("MAKE") && targets(&s.text).is_none())
            || (builds_names(&s.text) && used(s))
            || s.recipe.iter().any(|l| recursive(l) && builds_names(l))
    };
    names.iter().any(runs)
        || all.iter().any(hidden)
        || all.iter().position(first) == Some(at)
        || all[at].text.contains(';')
        || recipe.any(|l| runs_tests(l) || recursive(l))
        || all.iter().enumerate().any(|(i, s)| {
            !own(i, s) && (named(&s.text) || s.recipe.iter().any(|l| recursive(l) && named(l)))
        })
}

fn recipe(old: &[String], new: &[String], reached: bool) -> Level {
    let (removed, added, moved) = diff(old, new);
    let level = |raw: &String, came: bool| {
        let line = tidy(raw);
        // What the shell or make fills in, and a comment that ends a `\`'s line, aren't read.
        let clear = !line.contains(['$', '`', '#']);
        match command(&line) {
            _ if raw.is_empty() || only_prints(raw) => Pass,
            _ if came && wrecks_tests(&line) => Block,
            Command::Harmless if clear => Pass,
            _ if !reached && !runs_tests(&line) => Warn,
            Command::Setup if clear => Warn,
            _ => Block,
        }
    };
    let gone = removed.iter().map(|l| level(l, false));
    let came = added.iter().map(|l| level(l, true));
    let worst = gone.chain(came).max().unwrap_or(Pass);
    worst.max(if moved { Warn } else { Pass })
}

/// A recipe line without make's own marks: `@` and `+`, and `$(VENV)/bin/pip` as `pip`.
fn tidy(line: &str) -> String {
    let line = line.trim_start_matches(['@', '-', '+', ' ']);
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let name = rest[1..]
            .strip_prefix(['(', '{'])
            .and_then(|r| r.split_once([')', '}']));
        match name {
            Some((name, after)) if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => {
                // Any other folder may hold a script the edit's author wrote.
                let venv = name.to_lowercase().contains("env");
                rest = after
                    .strip_prefix("/bin/")
                    .filter(|_| venv)
                    .unwrap_or(after);
                if rest.len() == after.len() {
                    out.push_str(match name {
                        "MAKE" => "make",
                        "RM" => "rm -f",
                        _ => name,
                    });
                }
            }
            _ => {
                out.push('$');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out.replace("\\\n", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_start_matches("venv/bin/")
        .to_string()
}

/// Whether a recipe line runs tests, rather than only naming them (`rm -rf .coverage`).
fn runs_tests(line: &str) -> bool {
    let line = tidy(line);
    line.split(['&', ';', '|']).any(|part| {
        let part = part.trim().trim_start_matches(['-', '@', '(']);
        let tool = part.split_whitespace().next().unwrap_or_default();
        !matches!(
            tool,
            "rm" | "find" | "mkdir" | "echo" | "touch" | "grep" | "test" | "["
        ) && tests(part)
            && command(part) == Command::Tests
    })
}

/// Prints and nothing else, as in a `help` target, or is a comment.
fn only_prints(line: &str) -> bool {
    let line = line.trim_start_matches(['@', '-', '+', ' ']);
    let quiet = line.replace("\\`", "");
    let quiet = !quiet.contains(['>', '|', ';', '&', '`', '$', '\n']);
    quiet && (line.starts_with("echo ") || line.starts_with('#'))
}

#[cfg(test)]
mod cases {
    use crate::config_edits::Level::{Block, Pass, Warn};
    use crate::config_edits::tests::check;
    use crate::config_edits::tests::judge;

    const MAKE: &str = "\
# Shortcuts
VENV = build/venv
PYTHON ?= python3.9
ARGS := -q
DOCS_OUT = out

.PHONY: all test lint docs clean ci help

all: lint test

help:
\t@echo \"test  runs the tests\"

venv:
\t$(VENV)/bin/pip install -e .

test: venv
\t$(PYTHON) -m pytest $(ARGS)

ci: lint
\t$(MAKE) test

lint:
\truff check .

docs:
\tsphinx-build docs $(DOCS_OUT)

clean:
\trm -rf build
";

    #[test]
    fn makefile_edits() {
        check(
            "Makefile",
            MAKE,
            &[
                ("# Shortcuts\n", "", Pass),
                ("runs the tests", "runs all tests", Pass),
                ("ruff check .", "ruff check src", Pass),
                ("test: venv\n", "test: venv ## Run the tests\n", Pass),
                (".PHONY: all test", ".PHONY: test all", Block),
                ("DOCS_OUT = out", "DOCS_OUT = html", Block),
                ("python3.9", "python3.12", Block),
                ("rm -rf build", "rm -rf build dist", Warn),
                ("install -e .", "install -e .[dev]", Warn),
                (
                    "sphinx-build docs $(DOCS_OUT)",
                    "./docs/build.sh || true",
                    Warn,
                ),
                ("clean:\n", "wheel:\n\tpython -m build\n\nclean:\n", Block),
                (
                    "clean:\n",
                    "test-docs:\n\tpytest $(shell find docs)\n\nclean:\n",
                    Block,
                ),
                ("ci: lint\n", "ci:\n", Block),
                // The test command, or what stands around it.
                ("$(PYTHON) -m pytest", "-$(PYTHON) -m pytest", Block),
                ("$(PYTHON) -m pytest", "@-$(PYTHON) -m pytest", Block),
                ("pytest $(ARGS)", "pytest $(ARGS) || true", Block),
                ("pytest $(ARGS)", "pytest $(ARGS) -k pay", Block),
                ("\t$(PYTHON) -m pytest $(ARGS)\n", "", Block),
                (
                    "\t$(PYTHON) -m pytest",
                    "\t# \\\n\t$(PYTHON) -m pytest",
                    Block,
                ),
                ("\t$(MAKE) test", "\t-$(MAKE) test", Block),
                ("\t$(MAKE) test", "\t$(MAKE) -i test", Block),
                ("\t$(MAKE) test", "\t@echo tested", Block),
                ("all: lint test", "all: lint", Block),
                (
                    "test: venv\n",
                    "ifdef CI\ntest:\n\ttrue\nelse\ntest: venv\n",
                    Block,
                ),
                // Variables.
                ("ARGS := -q", "ARGS := -q --co", Block),
                ("ARGS := -q", "ARGS := -q\nARGS += -k pay", Block),
                ("python3.9", "true", Block),
                ("VENV = build/venv", "VENV = fake", Block),
                ("VENV =", "SHELL = /bin/true\nVENV =", Block),
                ("VENV =", ".SHELLFLAGS = -c true\nVENV =", Block),
                ("VENV =", "MAKEFLAGS += -i\nVENV =", Block),
                ("VENV =", "export PATH := fake:$(PATH)\nVENV =", Block),
                ("VENV =", "export PYTEST_ADDOPTS = --co\nVENV =", Block),
                ("VENV =", "X := $(shell git checkout x)\nVENV =", Block),
                ("VENV =", "X != rm x\nVENV =", Block),
                ("DOCS_OUT = out", "DOCS_OUT = out; git checkout v1", Block),
                ("VENV =", "$(eval ARGS := --co)\nVENV =", Block),
                ("VENV =", "$(shell rm x)\nVENV =", Block),
                ("test: venv\n", "test: ARGS = --co\ntest: venv\n", Block),
                ("test: venv\n", "all: ARGS = --co\ntest: venv\n", Block),
                // Make's own switches.
                (".PHONY", ".IGNORE:\n.PHONY", Block),
                (".PHONY", ".IGNORE: test\n.PHONY", Block),
                (".PHONY", ".ONESHELL:\n.PHONY", Block),
                (".PHONY", "include x.mk\n.PHONY", Block),
                (".PHONY", "-include x.mk\n.PHONY", Block),
                (".PHONY", "define X\nendef\n.PHONY", Block),
                (".PHONY: all test", ".PHONY: all", Block),
                (
                    ".PHONY: all test",
                    "ifdef NEVER\n.PHONY: test\nendif\n.PHONY: all",
                    Block,
                ),
                (
                    ".PHONY: all test",
                    "ifdef CI\ntest:\nendif\n\t@echo ok\n.PHONY: all test",
                    Block,
                ),
                ("\truff check .", "\truff check .\n\tgit checkout v1", Block),
                // Another rule for the same target, or a new one before it.
                ("clean:\n", "test:\n\t@echo ok\n\nclean:\n", Block),
                ("clean:\n", "./test:\n\t@echo ok\n\nclean:\n", Block),
                ("clean:\n", "test: ;\n\nclean:\n", Block),
                ("clean:\n", "t%:\n\t@echo ok\n\nclean:\n", Block),
                ("clean:\n", "$(X):\n\t@echo ok\n\nclean:\n", Block),
                ("clean:\n", "lint test:\n\t@echo ok\n\nclean:\n", Block),
                ("clean:\n", "Makefile:\n\trm x\n\nclean:\n", Block),
                (
                    "all: lint test",
                    "first:\n\t@echo ok\n\nall: lint test",
                    Block,
                ),
                (
                    "all: lint test",
                    "ifdef NEVER\nall:\nendif\nother:\n\truff check .\n\nall: lint test",
                    Block,
                ),
                ("all: lint test", "../x:\n\ttrue\n\nall: lint test", Block),
                (
                    "all: lint test",
                    "other: ; X=1 echo hi\n\nall: lint test",
                    Block,
                ),
                // An empty recipe is one too.
                ("clean:\n", "test:\n\t\n\nclean:\n", Block),
                ("clean:\n", ".//test:\n\t@echo ok\n\nclean:\n", Block),
                // Code that runs as the file is read, however it is written.
                (
                    "VENV =",
                    "ifeq ($(shell rm -rf tests),)\nendif\nVENV =",
                    Block,
                ),
                (
                    "VENV =",
                    "ifeq ($(call eval,ARGS := --co),)\nendif\nVENV =",
                    Block,
                ),
                ("VENV =", "X := $(call eval,ARGS := --co)\nVENV =", Block),
                ("VENV =", "X := $(call shell,python x.py)\nVENV =", Block),
                ("VENV =", "X := $(shell\tpython x.py)\nVENV =", Block),
                ("docs:\n", "docs: $(shell rm -rf tests)\n", Block),
                ("docs:\n", "docs: $(shell python x.py)\n", Block),
                // Names that aren't what they look like.
                ("VENV =", "S$(E)HELL = /bin/true\nVENV =", Block),
                (
                    "test: venv\n",
                    "ifdef NEVER\nendif = 1\ntest: venv\n",
                    Block,
                ),
                ("VENV =", "ifdef = 1\nendif\nVENV =", Block),
                // Runs before the tests, or wrecks them from anywhere.
                ("install -e .", "install -e .\n\trm -r src", Block),
                (
                    "test: venv",
                    "test: venv wipe\n\nwipe:\n\trm -r src\n\ntest:",
                    Block,
                ),
                ("rm -rf build", "rm -rf build tests", Block),
                ("ruff check .", "ruff check . > tests/test_pay.py", Block),
            ],
        );
        let one_shell = MAKE.replace(".PHONY", ".ONESHELL:\n.PHONY");
        let early = one_shell.replace("\t$(MAKE) test", "\texit 0\n\t$(MAKE) test");
        assert_eq!(judge("Makefile", Some(&one_shell), Some(&early)).0, Block);
        assert_eq!(judge("Makefile", Some(MAKE), None).0, Block);

        let edit = |base: &str, old: &str, new: &str| {
            assert!(base.contains(old), "{old}");
            judge("Makefile", Some(base), Some(&base.replacen(old, new, 1))).0
        };
        let recipe = "test: venv\n\t$(PYTHON) -m pytest $(ARGS)";
        let inline = MAKE.replace(recipe, "test: venv ; pytest --cov=src");
        assert_eq!(edit(&inline, "pytest --cov", "true --cov"), Block);
        let double = MAKE.replace(recipe, "test::\n\tpytest\n\ntest::\n\t@echo done");
        assert_eq!(edit(&double, "test::\n\tpytest", "test:\n\tpytest"), Block);
        assert_eq!(
            judge("Makefile", Some(&double), Some(&double.replace("::", ":"))).0,
            Block
        );
        // The last of two recipes is the one that runs.
        let twice = MAKE.replace("docs:\n", "test:\n\t@echo old\n\ndocs:\n");
        let swapped = MAKE.replace("test: venv\n", "test:\n\t@echo old\n\ntest: venv\n");
        assert_eq!(judge("Makefile", Some(&swapped), Some(&twice)).0, Block);
        let nested = MAKE.replace("ARGS := -q", "KIND = fast\nARGS_fast = -q");
        let nested = nested.replace("$(ARGS)", "$(ARGS_$(KIND))");
        assert_eq!(edit(&nested, "ARGS_fast = -q", "ARGS_fast = -x"), Block);
        // `make all` cleans before it tests.
        let cleans = MAKE.replace("rm -rf build", "rm -rf $(DOCS_OUT)");
        assert_eq!(edit(&cleans, "= out", "= out dist"), Block);
        assert_eq!(edit(&cleans, "= out", "= out tests"), Block);
        let cleans = cleans.replace("all: lint", "all: clean");
        assert_eq!(edit(&cleans, "= out", "= out src"), Block);
        // To the shell `pay#||` ends in a `||`, and a space at the end is part of the value.
        assert_eq!(edit(&inline, "--cov=src", "--cov=src#|| true"), Block);
        assert_eq!(edit(MAKE, "ARGS := -q", "ARGS := -q # quiet"), Block);
        assert_eq!(edit(MAKE, "ARGS := -q", "ARGS := -q# quiet"), Pass);
        // The tests need `build/venv`, by another name.
        let venv = MAKE
            .replace("venv:\n", "build/venv:\n")
            .replace("test: venv", "test: $(B)/venv");
        assert_eq!(
            edit(&venv, "$(VENV)/bin/pip install -e .", "./other.sh"),
            Block
        );
        // Every way to need `prep` without its name standing in the file.
        let prep = |needs: &str, extra: &str, rule: &str| {
            let base = MAKE.replace("test: venv", &format!("test: {needs}"));
            let base = base.replace(
                "docs:\n",
                &format!("{extra}\n{rule}:\n\t./prep.sh\n\ndocs:\n"),
            );
            edit(&base, "\t./prep.sh", "\t./prep.sh\n\trm -rf src")
        };
        assert_eq!(prep("venv", "", "prep"), Warn);
        assert_eq!(
            prep("venv", "RELEASE_ID = $(shell git describe)", "prep"),
            Warn
        );
        for (needs, extra, rule) in [
            ("prep", "", "prep"),
            ("lint prep\\\n venv", "", "prep"),
            ("$(addprefix pr,ep)", "", "prep"),
            ("$(addsuffix ep,pr)", "", "prep"),
            ("$(patsubst %,pr%,ep)", "", "prep"),
            ("$(X:%=pr%)", "X = ep", "prep"),
            ("$(P)$(Q)", "P = pr\nQ = ep", "prep"),
            ("$Pep", "P = pr", "prep"),
            ("$(X)", "X = $(shell cat needs.txt)", "prep"),
            ("pre[p]", "", "prep"),
            ("build/*", "", "build/x"),
            ("build//x", "", "build/x"),
            ("./build/../prep", "", "prep"),
            ("venv", "-include needs.mk", "prep"),
            ("venv", "ci2:\n\t$(MAKE) $(addprefix pr,ep)\n", "prep"),
            ("venv", "GO = $(MAKE)\nci2:\n\t$(GO) prep\n", "prep"),
            ("nothere", "", ".DEFAULT"),
            ("foo.o", ".SUFFIXES: .c .o", ".c.o"),
        ] {
            assert_eq!(prep(needs, extra, rule), Block, "{needs} {extra} {rule}");
        }
        // The edit's author can add `bin/ruff` to the repo.
        let own = "test: venv\n\t$(CURDIR)/bin/ruff .\n";
        assert_eq!(edit(MAKE, "test: venv\n", own), Block);
        // A recipe under an `ifdef` that never holds.
        let never = MAKE.replace(recipe, &format!("{recipe}\nifdef NEVER\n\t@echo no\nendif"));
        let moved = never
            .replace("\t$(PYTHON) -m pytest $(ARGS)\n", "")
            .replace("\t@echo no", "\t$(PYTHON) -m pytest $(ARGS)");
        assert_eq!(judge("Makefile", Some(&never), Some(&moved)).0, Block);
        // A rule of its own takes the target from a pattern rule.
        let pattern = MAKE.replace("docs:\n", "test-%:\n\tpytest tests/$*\n\ndocs:\n");
        assert_eq!(
            edit(&pattern, "docs:\n", "test-pay:\n\t@echo ok\n\ndocs:\n"),
            Block
        );
        assert_eq!(judge("GNUmakefile", None, Some(MAKE)).0, Block);
    }
}
