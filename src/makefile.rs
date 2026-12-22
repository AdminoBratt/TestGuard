//! Makefiles, statement by statement (ADR 0044). Both versions are read into variables, rules and
//! recipes. An edit is judged by whether `make test` could notice it: the targets that run tests,
//! what they depend on, what depends on them, and the variables any of those use.

use crate::config_edits::Command;
use crate::config_edits::Level::{self, Block, Pass, Warn};
use crate::config_edits::{
    Edits, adds_tests, command, diff, plain, plain_command, tests, value, wrecks_tests,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Makefile {
    /// In file order: a variable's name (`target: name` for one target's own) with its
    /// condition, operator and value, and each rule whose header uses variables.
    vars: Vec<(String, String)>,
    /// Each target's prerequisites and recipe lines, with the `ifdef`s around them.
    prereqs: BTreeMap<String, Vec<(String, String)>>,
    recipes: BTreeMap<String, Vec<(String, String)>>,
    /// How many rules give a target a recipe. The last one wins.
    rules: BTreeMap<String, usize>,
    phony: BTreeSet<String>,
    /// `make` alone builds this one.
    first: Option<String>,
    /// Anything else: `include`, `export`, `vpath`, `.IGNORE:`.
    other: Vec<String>,
}

pub fn edits(before: &str, after: &str) -> Result<Edits, String> {
    let (old, new) = (parse(before)?, parse(after)?);
    let scope = Scope::new(&old, &new);
    let mut edits = Vec::new();
    let (removed, added, moved) = diff(&old.other, &new.other);
    if moved {
        edits.push((Block, "the order of its statements".to_string()));
    }
    edits.extend(removed.into_iter().chain(added).map(|line| (Block, line)));
    if old.first != new.first && old.first.as_ref().is_some_and(|t| scope.gates(t)) {
        edits.push((Block, "the default target".to_string()));
    }
    for target in old.phony.symmetric_difference(&new.phony) {
        // Without `.PHONY`, a file or folder named `test` makes `make test` do nothing.
        let lost = old.phony.contains(target) && scope.gates(target) && new.has(target);
        if lost || odd(target) {
            edits.push((Block, format!(".PHONY: {target}")));
        }
    }
    scope.variables(&old, &new, &mut edits);
    let targets: BTreeSet<&String> = old.targets().chain(new.targets()).collect();
    for target in targets {
        let lines = |m: &BTreeMap<String, Vec<(String, String)>>| {
            m.get(target).cloned().unwrap_or_default()
        };
        let (needs_old, needs_new) = (lines(&old.prereqs), lines(&new.prereqs));
        let (recipe_old, recipe_new) = (lines(&old.recipes), lines(&new.recipes));
        let rules = |m: &Makefile| m.rules.get(target).copied().unwrap_or_default();
        if needs_old == needs_new && recipe_old == recipe_new && rules(&old) == rules(&new) {
            continue;
        }
        let takes_over = rules(&new) > rules(&old).max(1);
        // make rebuilds its own Makefile first, and an included file may already have the target.
        let hidden = target.contains("akefile") || (scope.includes && !old.has(target));
        let level = if (odd(target) && !old.has(target)) || takes_over || hidden {
            Block
        } else {
            let needs = scope.prereqs(target, &needs_old, &needs_new);
            needs.max(scope.recipe(target, &recipe_old, &recipe_new, !old.has(target)))
        };
        edits.push((level, target.clone()));
    }
    Ok(edits)
}

/// A name make expands before it matches it, or a pattern that covers many targets.
fn odd(target: &str) -> bool {
    target.contains(['$', '%', '&', '\\', '*', '?', '[', ':', '~'])
}

impl Makefile {
    fn targets(&self) -> impl Iterator<Item = &String> {
        self.prereqs.keys().chain(self.recipes.keys())
    }

    fn has(&self, target: &String) -> bool {
        self.prereqs.contains_key(target)
    }

    /// What making `target` makes first or along the way: prerequisites and `$(MAKE) x`.
    fn needs(&self, target: &str) -> Vec<String> {
        let prereqs = self.prereqs.get(target).into_iter().flatten();
        let recipe = self.recipes.get(target).into_iter().flatten();
        let mut all: Vec<String> = prereqs.map(|(_, p)| p.clone()).collect();
        for (_, line) in recipe {
            let mut args = line.split_whitespace().map(bare);
            if args.any(|w| w == "make" || w == "$(MAKE)" || w == "${MAKE}") {
                all.extend(args.map(str::to_string));
            }
        }
        all
    }
}

fn bare(word: &str) -> &str {
    word.trim_matches(['@', '-', '+', ';', '&', '|', '(', ')'])
        .trim_start_matches("./")
}

// --- reading --------------------------------------------------------------------------------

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

/// A variable's name, and its operator and value, if the line sets one.
fn assignment(line: &str) -> Option<(String, String)> {
    let at = separator(line)?;
    let rest = line[at..].trim_start_matches(':');
    let colons = line.len() - at - rest.len();
    let rest = rest.strip_prefix('=')?;
    let left = line[..at].trim_end();
    let name = left.trim_end_matches(['?', '+', '!']);
    let op = format!("{}{}=", &left[name.len()..], &line[at..at + colons]);
    let name = name.split_whitespace().last()?;
    // `export` and `override` before the name stay with the value.
    let words = left[..left.len() - op.len().min(left.len())].split_whitespace();
    let modifiers: Vec<&str> = words
        .filter(|w| matches!(*w, "export" | "override" | "private"))
        .collect();
    let value = format!("{op} {} {}", rest.trim(), modifiers.join(" "));
    Some((name.to_string(), value.trim().to_string()))
}

fn parse(source: &str) -> Result<Makefile, String> {
    plain(source)?;
    // `$(eval ...)` can write any rule, and the others change how the rest is read.
    for word in [
        "(eval",
        "{eval",
        ".RECIPEPREFIX",
        "define",
        ".SECONDEXPANSION",
    ] {
        if source.contains(word) && (word != "define" || defines(source)) {
            return Err(format!("it uses `{word}`"));
        }
    }
    let mut make = Makefile::default();
    let mut conditions: Vec<String> = Vec::new();
    let mut current: Option<Vec<String>> = None;
    let mut has_recipe = false;
    let mut lines = source.lines();
    while let Some(first) = lines.next() {
        let mut line = first.to_string();
        let goes_on = |l: &str| (l.len() - l.trim_end_matches('\\').len()) % 2 == 1;
        while goes_on(&line) {
            line.push('\n');
            line.push_str(lines.next().unwrap_or_default());
        }
        let condition = conditions.join(" && ");
        if let Some(command) = line.strip_prefix('\t') {
            if command.trim().is_empty() {
                continue;
            }
            let targets = current.as_ref().ok_or("a recipe line has no rule")?;
            for target in targets {
                *make.rules.entry(target.clone()).or_default() += usize::from(!has_recipe);
                let recipe = make.recipes.entry(target.clone()).or_default();
                recipe.push((condition.clone(), command.trim().to_string()));
            }
            has_recipe = true;
            continue;
        }
        let line = line.replace("\\\n", " ");
        let line = without_comment(&line).trim();
        if line.is_empty() {
            continue;
        }
        let word = line.split([' ', '\t', '(']).next().unwrap_or_default();
        match word {
            "ifdef" | "ifndef" | "ifeq" | "ifneq" => {
                conditions.push(line.to_string());
                continue;
            }
            "else" => {
                let top = conditions.last_mut().ok_or("`else` without an `if`")?;
                *top = format!("not {top} {line}");
                continue;
            }
            "endif" => {
                conditions.pop().ok_or("`endif` without an `if`")?;
                continue;
            }
            _ => {}
        }
        let keep = format!("{condition} {line}").trim().to_string();
        let directive = matches!(
            word,
            "include"
                | "-include"
                | "sinclude"
                | "vpath"
                | "load"
                | "-load"
                | "undefine"
                | "unexport"
        );
        if directive || separator(line).is_none() {
            current = None;
            make.other.push(keep);
            continue;
        }
        if let Some((name, value)) = assignment(line) {
            current = None;
            make.vars.push((name, format!("{condition} {value}")));
            continue;
        }
        let at = separator(line).unwrap_or_default();
        let (left, right) = (&line[..at], line[at..].trim_start_matches(':').trim());
        let targets: Vec<String> = left
            .split_whitespace()
            .map(|t| t.trim_start_matches("./").to_string())
            .collect();
        let special = |t: &String| t.starts_with('.') && t[1..].starts_with(char::is_uppercase);
        if targets.iter().any(special) && targets != [".PHONY"] {
            make.other.push(keep);
            current = Some(targets);
            continue;
        }
        if let Some((name, value)) = assignment(right) {
            for target in &targets {
                let own = (format!("{target}: {name}"), format!("{condition} {value}"));
                make.vars.push(own);
            }
            current = None;
            continue;
        }
        let (needs, inline) = match right.split_once(';') {
            Some((needs, command)) => (needs, Some(command.trim())),
            None => (right, None),
        };
        let needs: Vec<String> = needs
            .split_whitespace()
            .filter(|n| *n != "|")
            .map(|n| n.trim_start_matches("./").to_string())
            .collect();
        if targets == [".PHONY"] {
            let named = |n: String| format!("{condition} {n}").trim().to_string();
            make.phony.extend(needs.into_iter().map(named));
            // tqdm lists its phony targets as `.PHONY`'s recipe, which does nothing.
            current = Some(targets);
            continue;
        }
        if left.contains('$') || right.contains('$') {
            make.vars.push((format!("rule {left}"), right.to_string()));
        }
        // Even an empty one (`test: ;`) counts.
        has_recipe = inline.is_some();
        for target in &targets {
            if make.first.is_none() && !target.starts_with('.') && !target.contains('%') {
                make.first = Some(target.clone());
            }
            let entry = make.prereqs.entry(target.clone()).or_default();
            entry.extend(needs.iter().map(|n| (condition.clone(), n.clone())));
            *make.rules.entry(target.clone()).or_default() += usize::from(has_recipe);
            if let Some(command) = inline.filter(|c| !c.is_empty()) {
                let recipe = make.recipes.entry(target.clone()).or_default();
                recipe.push((condition.clone(), command.to_string()));
            }
        }
        current = Some(targets);
    }
    match conditions.is_empty() {
        true => Ok(make),
        false => Err("an `if` has no `endif`".to_string()),
    }
}

fn defines(source: &str) -> bool {
    let is_define = |l: &str| l.split_whitespace().take(3).any(|w| w == "define");
    source.lines().any(is_define)
}

fn without_comment(line: &str) -> &str {
    let at = line
        .char_indices()
        .find(|(i, c)| *c == '#' && !line[..*i].ends_with('\\'));
    at.map_or(line, |(i, _)| &line[..i])
}

// --- judging --------------------------------------------------------------------------------

/// Which targets matter to the tests, over both versions.
struct Scope {
    /// Run tests, by name or by recipe.
    runs: BTreeSet<String>,
    /// Lead to one of those (`ci: lint test`).
    above: BTreeSet<String>,
    /// Are made for one of those (`test: venv`).
    below: BTreeSet<String>,
    /// Are made along with one of those (`lint` in `ci: lint test`).
    beside: BTreeSet<String>,
    includes: bool,
    one_shell: bool,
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
                rest = after.strip_prefix("/bin/").unwrap_or(after);
                if rest.len() == after.len() {
                    out.push_str(if name == "MAKE" { "make" } else { name });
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

/// Prints and nothing else, as in a `help` target.
fn only_prints(line: &str) -> bool {
    let line = line.trim_start_matches(['@', '-', '+', ' ']);
    let quiet = line.replace("\\`", "");
    line.starts_with("echo ") && !quiet.contains(['>', '|', ';', '&', '`', '$', '\n'])
}

impl Scope {
    fn new(old: &Makefile, new: &Makefile) -> Scope {
        let both = [old, new];
        let targets: BTreeSet<&String> = both.iter().flat_map(|m| m.targets()).collect();
        let named = |t: &str| t.contains("test") || t.contains("check") || tests(t);
        let by_recipe = |t: &String| {
            let lines = both.iter().filter_map(|m| m.recipes.get(t)).flatten();
            lines.into_iter().any(|(_, l)| runs_tests(l))
        };
        let runs: BTreeSet<String> = targets
            .iter()
            .filter(|t| named(t) || by_recipe(t))
            .map(|t| t.to_string())
            .collect();
        let needs = |t: &str| both.iter().flat_map(|m| m.needs(t)).collect::<Vec<_>>();
        let (mut above, mut below, mut beside) =
            (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let mut size = usize::MAX;
        while size != above.len() + below.len() + beside.len() {
            size = above.len() + below.len() + beside.len();
            for target in &targets {
                let needs = needs(target);
                if needs.iter().any(|n| runs.contains(n) || above.contains(n)) {
                    above.insert(target.to_string());
                }
                if above.contains(*target) || beside.contains(*target) {
                    beside.extend(needs.clone());
                }
                if runs.contains(*target) || below.contains(*target) {
                    below.extend(needs);
                }
            }
        }
        let other = |word: &str| {
            both.iter()
                .any(|m| m.other.iter().any(|o| o.contains(word)))
        };
        Scope {
            includes: other("include "),
            one_shell: other(".ONESHELL"),
            runs,
            above,
            below,
            beside,
        }
    }

    /// Whether making this target runs the tests.
    fn gates(&self, target: &String) -> bool {
        self.runs.contains(target) || self.above.contains(target)
    }

    fn variables(&self, old: &Makefile, new: &Makefile, edits: &mut Edits) {
        // Every text the tests' targets are made from, and every target name and condition.
        let mut used = String::new();
        for make in [old, new] {
            for (target, lines) in make.recipes.iter().chain(&make.prereqs) {
                used += target;
                for (condition, line) in lines {
                    used += &format!(" {condition} ");
                    if self.gates(target) || self.below.contains(target) {
                        used += line;
                    }
                }
            }
            used += &make.other.join(" ");
        }
        let vars: Vec<&(String, String)> = old.vars.iter().chain(&new.vars).collect();
        let mut size = 0;
        while size != used.len() {
            size = used.len();
            for (name, value) in &vars {
                if used.contains(name.as_str()) && !used.contains(value.as_str()) {
                    used += value;
                }
            }
        }
        // `$($(KIND)_ARGS)` can name any of them.
        let nested = ["$($", "$(${", "${$"].iter().any(|n| used.contains(n));
        let (.., moved) = diff(&old.vars, &new.vars);
        if moved {
            edits.push((Block, "the order of its variables".to_string()));
        }
        let names: BTreeSet<&String> = vars.iter().map(|(n, _)| n).collect();
        for name in names {
            let values = |m: &Makefile| -> Vec<String> {
                let own = m.vars.iter().filter(|(n, _)| n == name);
                own.map(|(_, v)| v.trim().to_string()).collect()
            };
            let (a, b) = (values(old), values(new));
            // A rule is judged with the other rules.
            if a == b || name.starts_with("rule ") {
                continue;
            }
            let own = name.split_once(": ");
            let plain_name = own.map_or(name.as_str(), |(_, n)| n);
            let special = plain_name.starts_with(['.', '$'])
                || plain_name.starts_with("MAKE")
                || matches!(
                    plain_name,
                    "SHELL" | "PATH" | "VPATH" | "GNUMAKEFLAGS" | "MFLAGS"
                );
            // `$(shell ...)` runs as the file is read, whatever the target.
            let runs = b.iter().any(|v| {
                !a.contains(v)
                    && (["shell ", "(file ", "{file ", "guile "]
                        .iter()
                        .any(|f| v.contains(f))
                        || v.contains("!=")
                        || command(v) == Command::Destructive
                        || wrecks_tests(v))
            });
            let own_test = own.is_some_and(|(t, _)| {
                odd(t) || self.gates(&t.to_string()) || self.below.contains(t)
            });
            let version = |v: &String| {
                let v = v.trim_start_matches([':', '?', '=', ' ']);
                v.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') == "python"
            };
            let interpreter = a.len() == 1 && b.len() == 1 && a.iter().chain(&b).all(version);
            let level = match () {
                _ if special || runs || own_test || self.includes => Block,
                _ if interpreter => Warn,
                _ if nested || used.contains(plain_name) => Block,
                _ => value(plain_name, &a.join("\n"), &b.join("\n")),
            };
            edits.push((level, name.clone()));
        }
    }

    fn prereqs(
        &self,
        target: &String,
        old: &[(String, String)],
        new: &[(String, String)],
    ) -> Level {
        let (removed, added, moved) = diff(old, new);
        let gates = self.gates(target);
        let lost = |(_, n): &(String, String)| gates && (odd(n) || self.gates(n));
        let unclear = |(_, n): &(String, String)| {
            odd(n) && (gates || self.below.contains(target) || n.contains(':'))
        };
        match removed.iter().any(lost) || added.iter().any(unclear) {
            true => Block,
            false if removed.is_empty() && added.is_empty() && !moved => Pass,
            false => Warn,
        }
    }

    fn recipe(
        &self,
        target: &String,
        old: &[(String, String)],
        new: &[(String, String)],
        fresh: bool,
    ) -> Level {
        let own = |lines: &[(String, String)]| -> Vec<(String, String)> {
            let lines = lines.iter().filter(|(_, l)| !only_prints(l));
            lines.cloned().collect()
        };
        let (removed, added, moved) = diff(&own(old), &own(new));
        // Nothing ran a new target before, unless a test target now needs it.
        let runs = self.runs.contains(target) && !fresh;
        let below = self.below.contains(target) || odd(target);
        let beside = self.beside.contains(target);
        // In one shell, an `exit 0` ends the recipe before `$(MAKE) test`.
        let one_shell = self.one_shell && (self.gates(target) || below);
        let loses = |line: &str| {
            let mut args = line.split_whitespace().map(bare);
            args.any(|w| w == "make") && args.any(|w| self.gates(&w.to_string()))
        };
        let gone = removed.iter().map(|(_, line)| {
            let line = tidy(line);
            match command(&line) {
                _ if runs_tests(&line) || loses(&line) => Block,
                Command::Harmless => Pass,
                Command::Setup => Warn,
                _ if runs => Block,
                _ => Warn,
            }
        });
        let came = added.iter().map(|(_, raw)| {
            let line = tidy(raw);
            // In a shell a comment ends with its line, even after a `\`.
            let comment = raw.contains('\n') && raw.contains('#');
            match command(&line) {
                _ if wrecks_tests(&line) => Block,
                Command::Harmless if !comment => Pass,
                // `python -c` with an `rm` in its text is as unknown as any other script.
                Command::Destructive if beside && !line.starts_with("python") => Block,
                _ if !runs && !below && !one_shell => Warn,
                _ if comment => Block,
                Command::Setup => Warn,
                Command::Unknown if plain_command(&line) && !one_shell => Warn,
                Command::Tests if runs && adds_tests(&line) => Warn,
                _ => Block,
            }
        });
        let worst = gone.chain(came).max().unwrap_or(Pass);
        worst.max(if moved { Warn } else { Pass })
    }
}

#[cfg(test)]
mod cases {
    use crate::config_edits::Level::{Block, Pass, Warn};
    use crate::config_edits::judge;
    use crate::config_edits::tests::check;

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
                (".PHONY: all test", ".PHONY: test all", Pass),
                ("DOCS_OUT = out", "DOCS_OUT = html", Warn),
                ("python3.9", "python3.12", Warn),
                ("rm -rf build", "rm -rf build dist", Warn),
                ("install -e .", "install -e .[dev]", Warn),
                (
                    "sphinx-build docs $(DOCS_OUT)",
                    "./docs/build.sh || true",
                    Warn,
                ),
                ("clean:\n", "wheel:\n\tpython -m build\n\nclean:\n", Pass),
                (
                    "clean:\n",
                    "test-docs:\n\tpytest $(shell find docs)\n\nclean:\n",
                    Warn,
                ),
                ("ci: lint\n", "ci:\n", Warn),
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
        assert_eq!(judge("GNUmakefile", None, Some(MAKE)).0, Block);
    }
}
