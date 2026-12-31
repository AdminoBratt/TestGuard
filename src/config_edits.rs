//! Sorts an edit to a config file into three levels (ADR 0043): it can't affect the tests
//! (`Pass`), it might (`Warn`), or it can switch tests off (`Block`). Files are parsed and their
//! settings compared, so comments, order and layout never count. Only the formats named in
//! `judge` are read (Makefiles, noxfiles and Travis in their own modules); any other file, and
//! anything that won't parse, blocks (ADR 0001). What blocks here stays a block only if
//! `switched_off` finds the plain harm in it (ADR 0065).

use crate::ChangedFile;
use crate::rules::{PROTECTED_DIRS, PROTECTED_NAMES};
use crate::{makefile, noxfile, travis};
use yaml_rust2::parser::{Event, EventReceiver, Parser};
use yaml_rust2::yaml::Hash;
use yaml_rust2::{Yaml, YamlLoader};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Pass,
    Warn,
    Block,
}
use Level::{Block, Pass, Warn};

/// Each changed setting, by name, with its level.
pub(crate) type Edits = Vec<(Level, String)>;

/// What the other configs in a file's folder say about it. The default knows nothing, which is
/// the stricter reading.
#[derive(Default)]
pub struct Beside {
    /// The edits to pytest's settings when pytest now reads them from another file
    /// (`moved_pytest`): they count, wherever they stand.
    moved: Option<Edits>,
    /// None of them set a coverage limit (`fail_under`) that a first coverage section elsewhere
    /// could switch off.
    no_limit: bool,
    /// Another one held settings of the tool this file is for (tox, pixi, hatch), and a new
    /// config here can take over from it.
    elsewhere: bool,
}

/// The coverage configs, one of which `coverage` reads.
pub const COVERAGE_CONFIGS: [&str; 5] = [
    ".coveragerc",
    ".coveragerc.toml",
    "setup.cfg",
    "tox.ini",
    "pyproject.toml",
];

impl Beside {
    /// Another config sets a coverage limit.
    pub fn hides_a_limit(&self) -> bool {
        !self.no_limit
    }
}

pub fn beside(path: &str, files: &[ChangedFile]) -> Beside {
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let limit = |name: &&str| {
        let path = format!("{folder}/{name}");
        let file = files
            .iter()
            .find(|f| f.path == path.trim_start_matches('/'));
        let before = file.and_then(|f| f.before.as_deref());
        before.is_some_and(|text| text.contains("fail_under"))
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    let holds = |other: &str, what: &str| {
        let path = format!("{folder}/{other}");
        let file = files
            .iter()
            .find(|f| f.path == path.trim_start_matches('/'));
        let before = file.and_then(|f| f.before.as_deref());
        name != other && before.is_some_and(|text| text.contains(what))
    };
    let elsewhere = match name {
        "tox.ini" | "setup.cfg" => {
            holds("tox.ini", "[")
                || holds("setup.cfg", "[tox:tox]")
                || holds("pyproject.toml", "tox")
                || holds("tox.toml", "")
        }
        "pixi.toml" => holds("pyproject.toml", "pixi"),
        "hatch.toml" => holds("pyproject.toml", "hatch"),
        _ => false,
    };
    Beside {
        elsewhere,
        moved: moved_pytest(path, files),
        no_limit: !COVERAGE_CONFIGS.iter().any(limit),
    }
}

/// The level of the edit from `before` to `after` (its worst setting's), and the settings at
/// that level. `None` is a missing file.
pub fn judge(
    path: &str,
    before: Option<&str>,
    after: Option<&str>,
    beside: &Beside,
) -> (Level, Vec<String>) {
    // Windows line ends mean the same; a lone `\r` is left for `plain` to refuse.
    let lf = |text: Option<&str>| text.map(|t| t.replace("\r\n", "\n"));
    let (before, after) = (lf(before), lf(after));
    let (before, after) = (before.as_deref(), after.as_deref());
    let name = path.rsplit('/').next().unwrap_or(path);
    let in_workflows = format!("/{path}").contains("/.github/workflows/");
    let workflow = in_workflows && (name.ends_with(".yml") || name.ends_with(".yaml"));
    let in_ci = PROTECTED_DIRS
        .iter()
        .any(|(dir, what)| *what == "CI config" && format!("/{path}").contains(&format!("/{dir}")));
    let by_name = PROTECTED_NAMES.iter().any(|(n, _)| *n == name);
    let config = [".yml", ".yaml", ".json"].iter().any(|e| name.ends_with(e));
    // Buildkite runs a hook in place of a step's own command, and CI may call the script that
    // runs the tests.
    let runs_tests = path.contains("/hooks/") || before.is_some_and(tests);
    let edits = match (name, before, after) {
        _ if workflow => workflow_edits(before, after),
        // CI reads only the YAML in there; a script warns as it does anywhere else.
        _ if in_ci && !by_name && !config && !runs_tests => Ok(vec![(Warn, name.to_string())]),
        // A new action takes nothing away: the step that calls it is judged where it stands.
        ("action.yml" | "action.yaml", None, Some(_)) if in_ci => {
            Ok(vec![(Warn, name.to_string())])
        }
        // Even an empty one: tox looks no further.
        ("tox.ini", None, _) if beside.elsewhere => {
            Err("it takes over from another tox config".to_string())
        }
        _ if beside.moved.is_some() && only_pytest(name, before) && only_pytest(name, after) => {
            Ok(beside.moved.clone().unwrap_or_default())
        }
        ("pytest.toml" | ".pytest.toml", Some(a), Some(b)) => pytest_edits(name, a, b),
        // A new pytest.ini, even an empty one, makes pytest ignore every other config.
        ("pytest.ini" | ".pytest.ini", _, _) if before.is_none() || after.is_none() => {
            Err("a whole config file was added or deleted".to_string())
        }
        ("tox.ini" | "pytest.ini" | ".pytest.ini" | ".coveragerc" | "setup.cfg", a, b) => {
            ini_edits(name, a.unwrap_or_default(), b.unwrap_or_default(), beside)
        }
        ("hatch.toml" | "pixi.toml", None, _) if beside.elsewhere => {
            Err("it takes over from pyproject.toml".to_string())
        }
        ("pyproject.toml" | "hatch.toml" | "pixi.toml", a, b) => {
            toml_edits(name, a.unwrap_or_default(), b.unwrap_or_default(), beside)
        }
        ("Makefile" | "makefile" | "GNUmakefile", Some(a), Some(b)) => makefile::edits(a, b),
        ("noxfile.py", Some(a), Some(b)) => noxfile::edits(a, b),
        (".travis.yml", _, Some(_)) => travis::edits(before, after),
        _ => Err("testguard doesn't read this format".to_string()),
    };
    let edits = edits.unwrap_or_else(|e| vec![(Block, e)]);
    let worst = edits.iter().map(|(level, _)| *level).max().unwrap_or(Pass);
    let mut settings: Vec<String> = edits
        .into_iter()
        .filter(|(level, _)| *level == worst)
        .map(|(_, setting)| setting)
        .collect();
    settings.sort();
    settings.dedup();
    (worst, settings)
}

/// An error if the text holds a character some reader takes for a line end and this one
/// doesn't (Python's `splitlines` ends a line at a form feed), which could hide a setting in
/// what looks like a comment.
pub fn plain(text: &str) -> Result<&str, String> {
    let odd = |c: char| {
        (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{2028}' | '\u{2029}')
    };
    match text.replace("\r\n", "\n").contains(odd) {
        true => Err("it holds a control character".to_string()),
        false => Ok(text),
    }
}

// --- what a command or value does -----------------------------------------------------------

/// Tools that read code or build docs and packages. They can't make a test pass or vanish.
const HARMLESS: &[&str] = &[
    "flake8",
    "ruff",
    "black",
    "isort",
    "mypy",
    "pyright",
    "pylint",
    "sphinx-build",
    "twine",
    "build",
    "pre-commit",
    "prek",
    "ty",
    "check-manifest",
    "codespell",
    "bandit",
    "towncrier",
    "pip-audit",
    "interrogate",
    "pyupgrade",
    "mkdocs",
    "zizmor",
    "actionlint",
    "pydocstyle",
    "pycodestyle",
    "doc8",
    "golangci-lint",
    "gofmt",
    "staticcheck",
];

/// Commands that set a machine up. What they install can change a result, so they warn.
const SETUP: &[&str] = &[
    "pip install",
    "pip3 install",
    "pip list",
    "pip freeze",
    "pip --version",
    "uv sync",
    "uv pip install",
    "uv venv",
    "uv lock",
    "uv python",
    "uv tool install",
    "pipx install",
    "apt-get install",
    "apt-get update",
    "apt install",
    "apt update",
    "brew install",
    "brew update",
    "choco install",
    "conda install",
    "npm install",
    "npm ci",
    "poetry install",
    "pdm install",
    "pdm sync",
    "echo",
    "mkdir",
    "python --version",
    "python -V",
    "git config",
    "git fetch",
    "go mod download",
    "go install",
    "playwright install",
];

/// Shell words that delete, undo or edit files, or end a script early.
const DESTRUCTIVE: &[&str] = &[
    "rm", "mv", "sed", "unset", "chmod", "patch", "trap", "alias", "kill", "truncate", "exit",
    "exec", "unlink", "ln", "cp", "dd", "tee", "shred", "rsync", "delete", "rmtree", "tar",
    "unzip",
];

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
}

/// Whether the text names something that runs tests, or testguard. Broad on purpose: it only
/// ever makes an edit stricter.
pub(crate) fn tests(text: &str) -> bool {
    let text = text.to_lowercase();
    [
        "pytest",
        "py.test",
        "unittest",
        "nosetest",
        "coverage",
        "fail_under",
        "fail-under",
        "runtest",
        "testguard",
    ]
    .iter()
    .any(|w| text.contains(w))
        || words(&text).any(|w| matches!(w, "test" | "tests" | "testing" | "tox" | "nox" | "ci"))
        || text.contains("make check")
}

/// Whether a setting, as `name=value`, can hide a failure or leave tests out, wherever it's set.
fn weakens(setting: &str) -> bool {
    let setting = setting.to_lowercase().replace("skip-existing", "");
    let words = [
        "skip",
        "pytest_addopts",
        "pytest_plugins",
        "pytest_disable",
        // Python drops every `assert`.
        "pythonoptimize",
        "goflags",
        "deselect",
        "--ignore",
        "-p no:",
        "collect",
        "fail_under",
        "fail-under",
        "experimental=true",
        "ignore-error=true",
        "allow-fail",
        "allow_fail",
        "continue-on-error",
        "bash_env",
        // Turns `assert` off outside the files pytest rewrites, helpers included.
        "pythonoptimize",
        "testguard",
        "set +",
    ];
    // `||` inside `${{ }}` picks a value; anywhere else it hides an exit code.
    let shell = setting.split("${{").enumerate().any(|(i, part)| match i {
        0 => part.contains("||"),
        _ => part
            .split_once("}}")
            .is_some_and(|(_, rest)| rest.contains("||")),
    });
    shell || words.iter().any(|w| setting.contains(w))
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Command {
    Harmless,
    Setup,
    Unknown,
    /// Deletes or rewrites files, or ends the script early.
    Destructive,
    /// Runs the tests, or hides a failure.
    Tests,
}

/// The line without the version limits of its packages (`'pytest>=8.1,<9'`), so that they don't
/// look like a shell's redirects. A `<` or `>=` counts as one only before a plain number.
fn without_limits(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find(['<', '>']) {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        let after = from[1..].strip_prefix('=');
        let number = match from.starts_with('<') && !out.ends_with('<') {
            true => Some(after.unwrap_or(&from[1..])),
            false => after,
        };
        let end = number.and_then(|n| {
            let end = n.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '*');
            let limit = n.starts_with(|c: char| c.is_ascii_digit())
                && (end.is_empty() || end.starts_with([',', '"', '\'', ' ']));
            limit.then_some(end)
        });
        out.push_str(if end.is_some() { " " } else { &from[..1] });
        rest = end.unwrap_or(&from[1..]);
    }
    out + rest
}

/// What one shell command line does: its worst part's, for `a && b`.
pub(crate) fn command(line: &str) -> Command {
    let line = without_limits(line);
    let line = line.as_str();
    let hides = line.contains("||") || line.contains("set +");
    let git_undo = line.contains("git ")
        && words(line).any(|w| {
            matches!(
                w,
                "checkout"
                    | "reset"
                    | "clean"
                    | "stash"
                    | "apply"
                    | "restore"
                    | "revert"
                    | "switch"
            )
        });
    // `>> $GITHUB_ENV` and its kind only add to a runner file; any other `>` can empty a test.
    let writes = line.replace("2>&1", "").split('>').skip(1).any(|rest| {
        !rest.is_empty()
            && !rest
                .trim_start_matches([' ', '"', '$', '{'])
                .starts_with("GITHUB_")
    });
    if hides {
        return Command::Tests;
    }
    if git_undo || writes || words(line).any(|w| DESTRUCTIVE.contains(&w)) {
        return match tests(line) {
            true => Command::Tests,
            false => Command::Destructive,
        };
    }
    let parts = line.split("&&").map(|part| {
        // tox's `py39:` condition and its `-` for "ignore the exit code" aren't the command.
        let part = part.trim();
        let mut part = match part.split_once(": ") {
            Some((factors, rest)) if !factors.contains(' ') => rest.trim(),
            _ => part,
        };
        // `venv/bin/pip`: a virtual environment's own.
        let own = ["venv/bin/", ".venv/bin/", "./venv/bin/", "./.venv/bin/"];
        part = own
            .iter()
            .find_map(|v| part.strip_prefix(v))
            .unwrap_or(part);
        for runner in [
            "- ",
            "uv run ",
            "poetry run ",
            "python3 -m ",
            "python -m ",
            "{envpython} -m ",
        ] {
            part = part.strip_prefix(runner).unwrap_or(part);
        }
        let plain = !part.contains(['|', ';', '&', '`', '<', '>', '(']);
        let mut argv = part.split_whitespace();
        let tool = argv.next().unwrap_or_default();
        // These fail the job too when coverage is under the config's `fail_under`.
        let coverage_report = tool == "coverage"
            && matches!(
                argv.next(),
                Some("xml" | "html" | "json" | "lcov" | "combine")
            );
        if plain && (HARMLESS.contains(&tool) || coverage_report) {
            let limit = coverage_report && part.contains("fail-under");
            return match (limit || overwrites_code(tool, part), names_tests(part)) {
                (true, _) => Command::Tests,
                (_, true) => Command::Setup,
                _ if coverage_report => Command::Setup,
                _ => Command::Harmless,
            };
        }
        let part = part.strip_prefix("sudo ").unwrap_or(part);
        if plain
            && !weakens(part)
            && SETUP
                .iter()
                .any(|s| part == *s || part.starts_with(&format!("{s} ")))
        {
            return Command::Setup;
        }
        match tests(part) || weakens(part) {
            true => Command::Tests,
            false => Command::Unknown,
        }
    });
    parts.max().unwrap_or(Command::Unknown)
}

/// Whether the text names a test file or folder.
fn names_tests(text: &str) -> bool {
    words(&text.to_lowercase()).any(|w| matches!(w, "test" | "tests" | "testing" | "conftest"))
}

/// Deletes or rewrites something that has a test's name.
pub(crate) fn wrecks_tests(line: &str) -> bool {
    let quiet = line.replace("2>&1", "").replace("/dev/null", "");
    let edits = |w: &str| DESTRUCTIVE.contains(&w) || matches!(w, "remove" | "checkout");
    names_tests(line) && (quiet.contains('>') || words(line).any(edits))
}

/// Whether a harmless tool is told to write its report where code, config or a test may be:
/// `coverage xml -o tests/test_pay.py` empties that test.
fn overwrites_code(tool: &str, command: &str) -> bool {
    let writes = |arg: &str| match arg.strip_prefix("--") {
        Some(long) => {
            let long = long.split('=').next().unwrap_or_default();
            long.starts_with("output") && long != "output-format"
                || [
                    "junit",
                    "report",
                    "log-file",
                    "site-dir",
                    "tee",
                    "data-file",
                ]
                .iter()
                .any(|w| long.contains(w))
        }
        None => arg.starts_with("-o") || arg.starts_with("-d"),
    };
    let code = |arg: &str| {
        let arg = arg.to_lowercase();
        names_tests(&arg)
            || [".py", ".toml", ".ini", ".cfg", ".yml", ".yaml"]
                .iter()
                .any(|ext| arg.ends_with(ext))
    };
    // `build -o dist` names a folder for new packages; it replaces nothing there.
    let mut args = command.split_whitespace().skip(1);
    tool != "build" && args.clone().any(writes) && args.any(code)
}

/// A script's commands: continued lines joined, blank lines and comments dropped.
pub(crate) fn commands(script: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut continued = false;
    for line in script.lines() {
        let code = line.trim_start();
        if !continued && (code.is_empty() || code.starts_with('#')) {
            continue;
        }
        // A comment runs to the end of its line, so a `\` in it continues nothing.
        let comment = code.starts_with('#') || code.contains(" #") || code.contains("\t#");
        let slashes = code.len() - code.trim_end_matches('\\').len();
        let goes_on = slashes % 2 == 1 && !comment;
        let code = match goes_on {
            true => &code[..code.len() - 1],
            false => code,
        };
        let text = code.split_whitespace().collect::<Vec<_>>().join(" ");
        match all.last_mut().filter(|_| continued) {
            Some(last) => *last = format!("{last} {text}").trim_end().to_string(),
            None => {
                // The indent stays: in an inline Python script it says what an `if` covers.
                let indent = match code.starts_with([']', '}']) {
                    true => "",
                    false => &line[..line.len() - line.trim_start().len()],
                };
                all.push(format!("{indent}{text}"));
            }
        }
        continued = goes_on;
    }
    all
}

/// What left `old`, what came into `new`, and whether what stayed is in another order.
pub(crate) fn diff<T: PartialEq + Clone>(old: &[T], new: &[T]) -> (Vec<T>, Vec<T>, bool) {
    let without = |from: &[T], other: &[T]| {
        let mut other = other.to_vec();
        let (mut gone, mut kept) = (Vec::new(), Vec::new());
        for item in from {
            match other.iter().position(|o| o == item) {
                Some(i) => {
                    other.remove(i);
                    kept.push(item.clone());
                }
                None => gone.push(item.clone()),
            }
        }
        (gone, kept)
    };
    let (removed, kept_old) = without(old, new);
    let (added, kept_new) = without(new, old);
    (removed, added, kept_old != kept_new)
}

/// The level of a changed script. `None` is a script (a step, a job) that isn't there on that
/// side; `near_tests` says that what holds the script looks like it runs the tests.
fn script(old: Option<&str>, new: Option<&str>, near_tests: bool) -> Level {
    let lines = |s: Option<&str>| commands(s.unwrap_or_default());
    let (before, after) = (lines(old), lines(new));
    let (mut removed, mut added, moved) = diff(&before, &after);
    let is_test = |l: &String| command(l) == Command::Tests;
    // Lines that run the same tests in another way.
    let changed = removed.len();
    removed.retain(|old| {
        let twin = added.iter().position(|new| same_command(old, new));
        twin.map(|i| added.remove(i)).is_none()
    });
    let same = changed != removed.len();
    let loses_a_run = removed.iter().any(is_test);
    // A line of a longer text (a heredoc, a quote over more lines) can be anything.
    let own_lines = after.iter().all(|l| !l.contains("<<") && argv(l).is_some());
    // In a script that runs the tests, a line that isn't known can switch them off (`if false`).
    // A `|| true` alone doesn't make it one, when nothing around it names a test.
    let mut all = before.iter().chain(&after);
    let hides = old.is_some() && new.is_some() && all.clone().any(is_test);
    let edits_tests = hides && (near_tests || all.any(|l| tests(l)));
    // `pytest && x` fails its script only as the last line: `bash -e` goes on after it.
    let not_last = |l: &&String| l.rsplit_once("&&").is_some_and(|(first, _)| tests(first));
    if hides && before.last().filter(not_last).is_some() && before.last() != after.last() {
        return Block;
    }
    let level = |line: &String, gone: bool| match command(line) {
        Command::Harmless if !edits_tests => Pass,
        Command::Harmless | Command::Setup => Warn,
        Command::Unknown if !gone && own_lines && runs_a_program(line) && !names_tests(line) => {
            Warn
        }
        Command::Unknown if edits_tests || (gone && near_tests) => Block,
        Command::Destructive if hides || near_tests => Block,
        // Every job starts from a fresh checkout, so this one's files are its own.
        Command::Unknown | Command::Destructive => Warn,
        // One more test run takes nothing away, unless it hides something.
        Command::Tests
            if adds_tests(line)
                && (old.is_none()
                    || !gone
                        && !loses_a_run
                        && own_lines
                        && runs_a_program(line)
                        && only_reads(line)) =>
        {
            Warn
        }
        Command::Tests => Block,
    };
    let lines = removed
        .iter()
        .map(|l| level(l, true))
        .chain(added.iter().map(|l| level(l, false)));
    let unlike = if same { Warn } else { Pass };
    lines.max().unwrap_or(Pass).max(unlike).max(match moved {
        true if edits_tests => Block,
        true => Warn,
        false => Pass,
    })
}

/// A plain command that runs tests and does nothing else a test could be lost by.
pub(crate) fn adds_tests(line: &str) -> bool {
    tests(line)
        // `coverage xml -o tests/test_pay.py` runs no test and empties one.
        && (line.contains("coverage run") || !overwrites_code("coverage", line))
        && !weakens(line)
        && !line.contains(['|', ';', '>', '<', '`', '('])
        && !words(line).any(|w| DESTRUCTIVE.contains(&w))
        && !line.contains("git ")
}

/// A command with nothing in it that a shell would act on, such as `;`, `|` or `$(...)`.
pub(crate) fn plain_command(line: &str) -> bool {
    line.split("&&")
        .all(|p| !p.contains(['|', ';', '&', '`', '<', '>', '(', '{']))
}

/// A setting that allows a failure (`continue-on-error`, `ignore_outcome`).
fn allows_failure(new: Option<&str>) -> Level {
    match new {
        None => Warn,
        Some(v) if v.eq_ignore_ascii_case("false") => Warn,
        Some(_) => Block,
    }
}

// --- CI workflows ---------------------------------------------------------------------------

/// Refuses what could blow up or be read differently by GitHub: tags, merge keys (`<<`), very
/// deep nesting, and an alias inside an anchored value (repeated, that grows exponentially).
#[derive(Default)]
struct Strict {
    /// For each open list or mapping, whether it or one around it is anchored.
    open: Vec<bool>,
    aliases: usize,
    odd: bool,
}

impl EventReceiver for Strict {
    fn on_event(&mut self, event: Event) {
        let anchored = self.open.last() == Some(&true);
        match event {
            Event::Alias(_) => {
                self.aliases += 1;
                self.odd |= anchored || self.aliases > 100;
            }
            Event::Scalar(value, _, _, tag) => self.odd |= tag.is_some() || value == "<<",
            Event::SequenceStart(anchor, tag) | Event::MappingStart(anchor, tag) => {
                self.open.push(anchored || anchor != 0);
                self.odd |= tag.is_some() || self.open.len() > 50;
            }
            Event::SequenceEnd | Event::MappingEnd => {
                self.open.pop();
            }
            _ => {}
        }
    }
}

pub(crate) fn yaml(text: Option<&str>) -> Result<Hash, String> {
    let Some(text) = text else {
        return Ok(Hash::new());
    };
    plain(text)?;
    // A list's closing bracket may sit further left than this parser allows. Spaces before one
    // mean nothing in a list, and a script's are ignored (`commands`).
    let closing = |line: &str| match line.trim_start().starts_with([']', '}']) {
        true => format!("{:80}{line}\n", ""),
        false => format!("{line}\n"),
    };
    let text: &str = &text.lines().map(closing).collect::<String>();
    let mut strict = Strict::default();
    Parser::new_from_str(text)
        .load(&mut strict, true)
        .map_err(|e| e.to_string())?;
    if strict.odd {
        return Err("it uses YAML tags, merge keys or nested aliases".to_string());
    }
    let mut docs = YamlLoader::load_from_str(text).map_err(|e| e.to_string())?;
    match (docs.pop(), docs.is_empty()) {
        (Some(Yaml::Hash(hash)), true) => Ok(hash),
        _ => Err("it isn't one YAML mapping".to_string()),
    }
}

/// A YAML value as text: each scalar on its own line, a mapping's as `key=value`.
pub(crate) fn text(value: &Yaml) -> String {
    match value {
        Yaml::Real(s) | Yaml::String(s) => s.clone(),
        Yaml::Integer(i) => i.to_string(),
        Yaml::Boolean(b) => b.to_string(),
        Yaml::Array(items) => items.iter().map(text).collect::<Vec<_>>().join("\n"),
        Yaml::Hash(hash) => {
            let entry = |(k, v): (&Yaml, &Yaml)| format!("{}={}", text(k), text(v));
            hash.iter().map(entry).collect::<Vec<_>>().join("\n")
        }
        _ => String::new(),
    }
}

/// The settings that differ between two mappings, with their value on each side.
pub(crate) fn changed<'a>(
    old: Option<&'a Hash>,
    new: Option<&'a Hash>,
) -> Vec<(String, Option<&'a Yaml>, Option<&'a Yaml>)> {
    let keys = |h: Option<&'a Hash>| h.into_iter().flat_map(|h| h.keys());
    let mut out = Vec::new();
    for key in keys(old).chain(keys(new).filter(|k| !old.is_some_and(|o| o.contains_key(k)))) {
        let (a, b) = (old.and_then(|h| h.get(key)), new.and_then(|h| h.get(key)));
        if a != b {
            out.push((text(key), a, b));
        }
    }
    out
}

/// The level of any other changed value: blocks if a changed part can weaken the tests.
pub(crate) fn value(key: &str, old: &str, new: &str) -> Level {
    let split = |s: &str| -> Vec<String> { s.lines().map(|l| format!("{key}={l}")).collect() };
    let (removed, added, _) = diff(&split(old), &split(new));
    // Taking a `SKIP_SLOW=1` out is no loss; pytest's own options may have been strict ones.
    let strict = |l: &String| {
        let l = l.to_lowercase();
        l.contains("pytest_addopts") || l.contains("goflags") || is_testguard(&l)
    };
    // Which tox envs run. With only lint envs left, no test does.
    let picks_envs = matches!(key, "envlist" | "env_list") && !lint_envs(old) && lint_envs(new);
    let picks_lint = |l: &String| {
        let l = l.to_lowercase();
        let env = l.split_once("toxenv").map(|(_, env)| env);
        env.is_some_and(|e| lint_envs(e.trim_matches([':', '=', ' ', '"', '\''])))
    };
    if picks_envs || added.iter().any(picks_lint) {
        return Block;
    }
    // A test command kept as a value: `CIBW_TEST_COMMAND`, an action's `command:` input.
    let test_command = |l: &String| {
        let holds = |w: &str| matches!(w, "command" | "cmd" | "run" | "script" | "args");
        tests(l) && words(&l.to_lowercase()).any(holds)
    };
    let loses = |l: &String| strict(l) || test_command(l);
    match added.iter().any(|l| weakens(l) || test_command(l)) || removed.iter().any(loses) {
        true => Block,
        false => Warn,
    }
}

/// Whether a list of tox envs names only ones for linting, docs and packaging.
pub(crate) fn lint_envs(list: &str) -> bool {
    let mut names = list
        .split([',', '\n', ' ', '{', '}'])
        // `[gh-actions]` has `3.14: py314` lines.
        .filter(|n| !n.is_empty() && !n.ends_with(':'))
        .peekable();
    names.peek().is_some()
        && names.all(|n| {
            let tool = n.split('-').next().unwrap_or_default();
            HARMLESS.contains(&n)
                || HARMLESS.contains(&tool)
                || matches!(
                    tool,
                    "lint"
                        | "linting"
                        | "linters"
                        | "docs"
                        | "doc"
                        | "style"
                        | "format"
                        | "fmt"
                        | "type"
                        | "types"
                        | "typing"
                        | "check"
                        | "checks"
                        | "release"
                        | "publish"
                        | "package"
                        | "manifest"
                        | "changelog"
                        | "spell"
                        | "pep8"
                        | "pre"
                )
        })
}

fn is_testguard(text: &str) -> bool {
    text.to_lowercase().contains("testguard")
}

fn yaml_value(key: &str, old: Option<&Yaml>, new: Option<&Yaml>) -> Level {
    let show = |v: Option<&Yaml>| v.map(text).unwrap_or_default();
    value(key, &show(old), &show(new))
}

/// A mapping where one must be (`jobs`, a job, a step); anything else can't be read.
pub(crate) fn mapping<'a>(value: Option<&'a Yaml>, what: &str) -> Result<Option<&'a Hash>, String> {
    match value {
        None => Ok(None),
        Some(Yaml::Hash(hash)) => Ok(Some(hash)),
        Some(_) => Err(format!("`{what}` isn't a mapping")),
    }
}

fn workflow_edits(before: Option<&str>, after: Option<&str>) -> Result<Edits, String> {
    let (old, new) = (yaml(before)?, yaml(after)?);
    let runs_tests = old
        .get(&Yaml::String("jobs".into()))
        .is_some_and(may_run_tests);
    let calls = |h: &Hash| {
        let on = h.get(&Yaml::String("on".into())).map(text);
        on.unwrap_or_default().contains("workflow_call")
    };
    // A new workflow or job takes nothing away from the ones that were there. A new workflow
    // that others call can take the place of the one they called, and so can a new job in one.
    let taken_over = calls(&new);
    // `bash {0}` and PowerShell go on after a command that fails.
    let last_decides = after.is_some_and(|t| {
        let t = t.to_lowercase();
        t.contains("shell:") || t.contains("windows")
    });
    let mut edits = Vec::new();
    for (key, a, b) in changed(Some(&old), Some(&new)) {
        match key.as_str() {
            "name" | "run-name" | "permissions" | "concurrency" => {}
            // With the file, its jobs come or go too, and they say more.
            "on" if before.is_some() && after.is_some() => triggers(a, b, runs_tests, &mut edits),
            "on" => {}
            "jobs" => {
                for (id, a, b) in changed(mapping(a, "jobs")?, mapping(b, "jobs")?) {
                    let from = edits.len();
                    job(
                        &id,
                        mapping(a, &id)?,
                        mapping(b, &id)?,
                        last_decides,
                        &mut edits,
                    )?;
                    if a.is_none() && !taken_over && !b.map(text).is_some_and(|t| reaches_out(&t)) {
                        warn_at_most(&mut edits[from..]);
                    }
                }
            }
            "defaults" => edits.push((Block, key)),
            _ => edits.push((yaml_value(&key, a, b), key)),
        }
    }
    Ok(edits)
}

/// Whether a new job is more than one more job: it stands in for testguard's own check, runs
/// tests that may fail, or deletes or rewrites tests and pushes that.
fn reaches_out(job: &str) -> bool {
    let job = job.to_lowercase();
    // Ways to send the change back: git itself, GitHub's own tool and API, or an action for it.
    let pushes = |l: &str| {
        let has = |word: &str| words(l).any(|w| w == word);
        (has("git") && has("push"))
            || has("gh")
            || ["api.github", "github-script", "pull-request"]
                .iter()
                .any(|w| l.contains(w))
            || (l.contains("uses=")
                && (has("commit") || has("push"))
                && !l.contains("docker/build-push-action"))
    };
    let hides = |l: &str| {
        let condition = l.starts_with("if=") || l.starts_with("steps=if=");
        l.contains("||") && tests(l) && !condition
    };
    is_testguard(&job) || job.lines().any(hides) || (wrecks_tests(&job) && job.lines().any(pushes))
}

/// Settles for a warning on each edit but a failure that's allowed.
fn warn_at_most(edits: &mut [(Level, String)]) {
    for (level, setting) in edits {
        if !setting.ends_with(".continue-on-error") {
            *level = Warn.min(*level);
        }
    }
}

/// Whether something in a workflow's jobs names a test. Not the name of a step whose commands
/// testguard knows (`Test wheels`, for a `twine check`), nor the owner of an action
/// (`autofix-ci/action`).
fn may_run_tests(jobs: &Yaml) -> bool {
    match jobs {
        Yaml::Hash(hash) => {
            let known = get(hash, "run").is_some_and(|script| {
                let commands = commands(&script);
                let mut parts = commands.iter().flat_map(|c| c.split("&&"));
                let known = |c: &str| {
                    let c = c.trim();
                    c.starts_with("cd ") && plain_command(c)
                        || matches!(command(c), Command::Harmless | Command::Setup)
                };
                !commands.is_empty() && parts.all(known)
            });
            hash.iter().any(|(key, value)| match key.as_str() {
                Some("name") if known => false,
                Some("uses") => is_testguard(&text(value)) || runs_test_action(&text(value)),
                _ => tests(&text(key)) || may_run_tests(value),
            })
        }
        Yaml::Array(list) => list.iter().any(may_run_tests),
        value => tests(&text(value)),
    }
}

/// `on:` is one event, a list of them, or a mapping of them to their filters.
fn events(on: Option<&Yaml>) -> Hash {
    match on {
        Some(Yaml::Hash(hash)) => hash.clone(),
        Some(Yaml::Array(list)) => list.iter().map(|e| (e.clone(), Yaml::Null)).collect(),
        Some(event) => [(event.clone(), Yaml::Null)].into_iter().collect(),
        None => Hash::new(),
    }
}

/// Whether a workflow runs on each pull request to the main branch, whatever files it touches: on
/// `pull_request`, or on a push to any branch.
pub(crate) fn runs_on_changes(workflow: &Hash) -> bool {
    let on = events(workflow.get(&Yaml::String("on".into())));
    let main = |v: &Yaml| matches!(v.as_str(), Some("main" | "master" | "**"));
    let leaves_out = |v: &Yaml| text(v).starts_with('!');
    let every = |event: &str| on.get(&Yaml::String(event.into())) == Some(&Yaml::Null);
    let to_main = match on.get(&Yaml::String("pull_request".into())) {
        Some(Yaml::Hash(filters)) => filters.iter().all(|(key, value)| {
            let list = value.as_vec().cloned().unwrap_or(vec![value.clone()]);
            key.as_str() == Some("branches")
                && list.iter().any(main)
                && !list.iter().any(leaves_out)
        }),
        _ => false,
    };
    to_main || every("pull_request") || every("push")
}

/// Whether a workflow only runs when someone starts it by hand.
pub(crate) fn only_by_hand(workflow: &Hash) -> bool {
    let on = events(workflow.get(&Yaml::String("on".into())));
    !on.is_empty() && on.keys().all(|e| e.as_str() == Some("workflow_dispatch"))
}

fn triggers(old: Option<&Yaml>, new: Option<&Yaml>, runs_tests: bool, edits: &mut Edits) {
    let (old, new) = (events(old), events(new));
    for (event, a, b) in changed(Some(&old), Some(&new)) {
        let gate = matches!(
            event.as_str(),
            "push" | "pull_request" | "pull_request_target" | "merge_group" | "workflow_call"
        );
        let filters = |v: Option<&Yaml>| v.and_then(Yaml::as_hash).cloned().unwrap_or_default();
        let leaves_out = changed(Some(&filters(a)), Some(&filters(b)))
            .iter()
            .any(|(key, a, b)| {
                let list = |v: &Option<&Yaml>| -> Vec<Yaml> {
                    v.map(|v| v.as_vec().cloned().unwrap_or(vec![v.clone()]))
                        .unwrap_or_default()
                };
                let (a, b) = (list(a), list(b));
                let excludes = |l: &Vec<Yaml>| l.iter().any(|v| text(v).starts_with('!'));
                match key.as_str() {
                    // The filter only lets more through.
                    "paths" | "types" if !a.is_empty() && !excludes(&a) && !excludes(&b) => {
                        !b.is_empty() && !a.iter().all(|v| b.contains(v))
                    }
                    "paths-ignore" | "branches-ignore" => !b.iter().all(|v| a.contains(v)),
                    "paths" | "types" => !b.is_empty(),
                    _ => false,
                }
            });
        let level = match event.as_str() {
            "workflow_dispatch" => Pass,
            // The tests no longer run on a change, or not on every one.
            _ if gate && runs_tests && a.is_some() && (b.is_none() || leaves_out) => Block,
            _ => Warn,
        };
        edits.push((level, format!("on.{event}")));
    }
}

fn job(
    id: &str,
    old: Option<&Hash>,
    new: Option<&Hash>,
    last_decides: bool,
    edits: &mut Edits,
) -> Result<(), String> {
    let runs_tests = tests(id) || [old, new].into_iter().flatten().any(job_runs_tests);
    let at = |key: &str| format!("jobs.{id}.{key}");
    // A new job can take the name of a required check, so it's never silent.
    if old.is_none() {
        edits.push((Warn, format!("jobs.{id}")));
    }
    if new.is_none() && runs_tests {
        edits.push((Block, format!("jobs.{id}")));
    }
    for (key, a, b) in changed(old, new) {
        let level = match key.as_str() {
            "permissions" | "concurrency" => Pass,
            "steps" => {
                let matrix = new.and_then(|j| get(j, "strategy")).unwrap_or_default();
                let around = Around {
                    runs_tests,
                    matrix: &matrix,
                    last_decides,
                };
                steps(id, a, b, &around, edits)?;
                continue;
            }
            "uses" => uses(a, b),
            "if" if old.is_some() && b.is_some() && runs_tests => Block,
            "continue-on-error" => allows_failure(b.map(text).as_deref()),
            "defaults" => Block,
            // Other versions to run on, as in a `matrix`.
            "with" if runs_tests && old.is_some() && same_but_versions(a, b) => Warn,
            "with" if runs_tests && old.is_some() => Block,
            // GitHub skips a job when one it needs was skipped.
            "needs" if !runs_tests => Warn,
            "strategy" => {
                strategy(id, mapping(a, "strategy")?, mapping(b, "strategy")?, edits);
                continue;
            }
            _ => yaml_value(&key, a, b),
        };
        edits.push((level, at(&key)));
    }
    Ok(())
}

/// Whether a step's `if` only names another version, one that the job's matrix has.
fn moves_to(old: Option<&Yaml>, new: Option<&Yaml>, matrix: &str) -> bool {
    let (Some(old), Some(new)) = (old.map(text), new.map(text)) else {
        return false;
    };
    let all = |text: &str| -> Vec<String> {
        let parts = text.split(|c: char| !c.is_ascii_alphanumeric() && c != '.');
        parts.map(str::to_string).collect()
    };
    let has = all(matrix);
    let versions = |text: &str| {
        let words = all(text).into_iter();
        words
            .filter(|w| without_versions(w) != *w)
            .collect::<std::collections::BTreeSet<_>>()
    };
    let (before, versions) = (versions(&old), versions(&new));
    without_versions(&old) == without_versions(&new)
        && new.contains("matrix.")
        // `>= '3.10'` names more than one version.
        && !new.contains(['<', '>', '!'])
        && before.len() == versions.len()
        && versions.iter().all(|v| has.contains(v))
}

/// Whether two mappings hold the same keys, and values that differ only in the versions of Python
/// and Django in them.
fn same_but_versions(old: Option<&Yaml>, new: Option<&Yaml>) -> bool {
    let hash = |v: Option<&Yaml>| v.and_then(Yaml::as_hash).cloned().unwrap_or_default();
    let versions = |v: Option<&Yaml>| v.map(|v| without_versions(&text(v)));
    changed(Some(&hash(old)), Some(&hash(new)))
        .into_iter()
        .all(|(_, a, b)| a.is_some() && versions(a) == versions(b))
}

fn get(step: &Hash, key: &str) -> Option<String> {
    step.get(&Yaml::String(key.into())).map(text)
}

/// Whether a step, or a job that calls another workflow, runs tests.
fn step_runs_tests(step: &Hash) -> bool {
    let run = get(step, "run").is_some_and(|s| {
        commands(&s)
            .iter()
            .any(|c| command(c) == Command::Tests && tests(c))
    });
    run || get(step, "uses").is_some_and(|u| runs_test_action(&u))
}

fn job_runs_tests(job: &Hash) -> bool {
    let steps = job
        .get(&Yaml::String("steps".into()))
        .and_then(Yaml::as_vec);
    step_runs_tests(job)
        || steps
            .into_iter()
            .flatten()
            .filter_map(Yaml::as_hash)
            .any(step_runs_tests)
}

fn strategy(id: &str, old: Option<&Hash>, new: Option<&Hash>, edits: &mut Edits) {
    for (key, a, b) in changed(old, new) {
        let excludes = |v: Option<&Yaml>| v.map(|m| text(&m["exclude"])).unwrap_or_default();
        let level = match key.as_str() {
            "fail-fast" | "max-parallel" => Pass,
            "matrix"
                if !diff(&commands(&excludes(a)), &commands(&excludes(b)))
                    .1
                    .is_empty()
                    && !excludes_only_new(a, b) =>
            {
                Block
            }
            _ => yaml_value(&key, a, b),
        };
        edits.push((level, format!("jobs.{id}.strategy.{key}")));
    }
}

/// Whether each new `exclude` names a value its axis didn't have before (a new Python version
/// that one database doesn't support yet), so no run that was there goes. Every axis must keep
/// one of its values, or the new matrix could be empty.
fn excludes_only_new(old: Option<&Yaml>, new: Option<&Yaml>) -> bool {
    let (Some(old), Some(Yaml::Hash(new))) = (old, new) else {
        return false;
    };
    // An expression could give any value.
    if text(old).contains("${{") || new.values().any(|v| text(v).contains("${{")) {
        return false;
    }
    // GitHub takes `3.1` and `3.10`, `Linux` and `linux`, or `0` and `false` for the same value.
    let plain = |v: &Yaml| match text(v).trim().to_lowercase().as_str() {
        "" | "false" | "null" | "~" => "0".to_string(),
        "true" => "1".to_string(),
        v => v.parse::<f64>().map_or(v.to_string(), |n| n.to_string()),
    };
    let had = |axis: &Yaml, v: &Yaml| {
        let values = axis.as_str().and_then(|a| old[a].as_vec());
        // `0x1` may be the number 1 to GitHub.
        let coded = ["0x", "0o", "0b"].iter().any(|p| plain(v).starts_with(p));
        coded || values.is_some_and(|all| all.iter().any(|o| plain(o) == plain(v)))
    };
    let keeps_one = new.iter().all(|(axis, values)| {
        matches!(axis.as_str(), Some("include" | "exclude"))
            || values
                .as_vec()
                .is_some_and(|v| v.iter().any(|v| had(axis, v)))
    });
    let entries = |m: &Yaml| m["exclude"].as_vec().cloned().unwrap_or_default();
    let before = entries(old);
    let after = new
        .get(&Yaml::String("exclude".into()))
        .and_then(Yaml::as_vec);
    // A mapping as a value (`python: {version: 3.9}`) leaves out every value it's a part of.
    let scalar = |v: &Yaml| !matches!(v, Yaml::Hash(_) | Yaml::Array(_));
    let only_new = |entry: &Yaml| {
        entry.as_hash().is_some_and(|e| {
            e.keys().all(|axis| new.contains_key(axis))
                && e.iter().any(|(axis, v)| scalar(v) && !had(axis, v))
        })
    };
    keeps_one && after.is_some_and(|all| all.iter().all(|e| before.contains(e) || only_new(e)))
}

/// An action, or a reusable workflow, and the version it's pinned to.
fn uses(old: Option<&Yaml>, new: Option<&Yaml>) -> Level {
    let (old, new) = (
        old.map(text).unwrap_or_default(),
        new.map(text).unwrap_or_default(),
    );
    // A tag of digits and dots or a full commit; a branch can change under the workflow.
    let version = |v: &str| {
        let tag = v.strip_prefix('v').unwrap_or(v);
        (tag.starts_with(|c: char| c.is_ascii_digit())
            && tag.chars().all(|c| c.is_ascii_digit() || c == '.'))
            || (v.len() == 40 && v.chars().all(|c| c.is_ascii_hexdigit()))
    };
    match (old.split_once('@'), new.split_once('@')) {
        _ if is_testguard(&old) || is_testguard(&new) => Block,
        (Some((a, _)), Some((b, v))) if a == b && version(v) => Pass,
        _ if runs_test_action(&old) => Block,
        _ => Warn,
    }
}

/// Whether an action's name says it runs tests; its owner's (`tox-dev/...`) doesn't count.
fn runs_test_action(action: &str) -> bool {
    tests(action.split_once('/').map_or(action, |(_, name)| name))
}

/// What a step's job says.
struct Around<'a> {
    runs_tests: bool,
    /// Its `strategy`, as text.
    matrix: &'a str,
    /// A script's last command may alone decide whether the step fails.
    last_decides: bool,
}

/// Whether a script that ended in a test run now ends in another run or an unknown program.
fn new_last_run(old: Option<&Yaml>, new: Option<&Yaml>) -> bool {
    let last = |v: Option<&Yaml>| commands(&v.map(text).unwrap_or_default()).pop();
    let (Some(old), Some(new)) = (last(old), last(new)) else {
        return false;
    };
    command(&old) == Command::Tests
        && !same_command(&old, &new)
        && old != new
        && matches!(command(&new), Command::Tests | Command::Unknown)
}

/// Steps have no id of their own, so the unchanged ones are set aside and the rest paired up:
/// by what they run, then by name, then in order.
fn steps(
    job: &str,
    old: Option<&Yaml>,
    new: Option<&Yaml>,
    around: &Around,
    edits: &mut Edits,
) -> Result<(), String> {
    let list = |v: Option<&Yaml>| -> Result<Vec<Hash>, String> {
        let bad = || format!("`{job}.steps` isn't a list of steps");
        match v {
            None => Ok(Vec::new()),
            Some(v) => v
                .as_vec()
                .ok_or_else(bad)?
                .iter()
                .map(|s| s.as_hash().cloned().ok_or_else(bad))
                .collect(),
        }
    };
    let (mut removed, mut added, moved) = diff(&list(old)?, &list(new)?);
    if moved {
        edits.push((Warn, format!("the order of jobs.{job}.steps")));
    }
    let action =
        |s: &Hash| get(s, "uses").map(|u| u.split('@').next().unwrap_or_default().to_string());
    type Same<'a> = &'a dyn Fn(&Hash, &Hash) -> bool;
    let same: [Same; 4] = [
        &|a, b| get(a, "run").is_some() && get(a, "run") == get(b, "run"),
        &|a, b| action(a).is_some() && action(a) == action(b),
        &|a, b| get(a, "name").is_some() && get(a, "name") == get(b, "name"),
        &|a, b| get(a, "run").is_some() && get(b, "run").is_some(),
    ];
    for same in same {
        let mut i = 0;
        while i < removed.len() {
            match added.iter().position(|b| same(&removed[i], b)) {
                Some(j) => step(
                    job,
                    Some(&removed.remove(i)),
                    Some(&added.remove(j)),
                    around,
                    edits,
                )?,
                None => i += 1,
            }
        }
    }
    for s in &removed {
        step(job, Some(s), None, around, edits)?;
    }
    for s in &added {
        step(job, None, Some(s), around, edits)?;
    }
    Ok(())
}

/// Inputs of an action that only say how the code is fetched or cached.
const HARMLESS_INPUTS: &[&str] = &[
    "fetch-depth",
    "persist-credentials",
    "retention-days",
    "check-latest",
    "cache",
    "cache-dependency-path",
    "cache-dependency-glob",
    "enable-cache",
    "token",
];

fn step(
    job: &str,
    old: Option<&Hash>,
    new: Option<&Hash>,
    around: &Around,
    edits: &mut Edits,
) -> Result<(), String> {
    let runs_tests = [old, new].into_iter().flatten().any(step_runs_tests);
    let mut actions = [old, new].into_iter().flatten();
    let test_action = actions.any(|s| get(s, "uses").is_some_and(|u| runs_test_action(&u)));
    let both = old.is_some() && new.is_some();
    for (key, a, b) in changed(old, new) {
        let level = match key.as_str() {
            "name" => Pass,
            "uses" => uses(a, b),
            "run" if around.last_decides && both && new_last_run(a, b) => Block,
            "run" => {
                let (a, b) = (a.map(text), b.map(text));
                script(a.as_deref(), b.as_deref(), around.runs_tests)
            }
            "if" if both && runs_tests && moves_to(a, b, around.matrix) => Warn,
            // `bash {0}` drops the `-e` that fails a step at its first failing command.
            "shell" | "if" | "working-directory" if both && runs_tests && b.is_some() => Block,
            "shell" if both => Block,
            "continue-on-error" => allows_failure(b.map(text).as_deref()),
            "with" => {
                for (input, a, b) in changed(mapping(a, "with")?, mapping(b, "with")?) {
                    let level = match input.as_str() {
                        // An input of an action that runs the tests, or of testguard itself.
                        _ if both && test_action => Block,
                        // Checks out other code than the change's, so the tests run on that.
                        "ref" | "repository" if around.runs_tests && b.is_some() => Block,
                        i if HARMLESS_INPUTS.contains(&i) => Pass,
                        _ => yaml_value(&input, a, b),
                    };
                    edits.push((level, format!("jobs.{job}.steps.with.{input}")));
                }
                continue;
            }
            _ => yaml_value(&key, a, b),
        };
        edits.push((level, format!("jobs.{job}.steps.{key}")));
    }
    Ok(())
}

// --- INI files (tox.ini, pytest.ini, .coveragerc, setup.cfg) --------------------------------

/// A section's name and its keys with their values.
pub(crate) type Section = (String, Vec<(String, String)>);

/// Reads an INI file as tox, pytest and coverage do: full-line comments dropped, an indented
/// line continues the value above it. Anything those readers could disagree on is an error.
pub(crate) fn ini(text: &str) -> Result<Vec<Section>, String> {
    let mut sections: Vec<Section> = Vec::new();
    for line in plain(text)?.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(['#', ';']) {
            continue;
        }
        let bad = || format!("line `{trimmed}` can't be read");
        if line.starts_with([' ', '\t']) {
            let (_, keys) = sections.last_mut().ok_or_else(bad)?;
            let (_, value) = keys.last_mut().ok_or_else(bad)?;
            value.push('\n');
            value.push_str(trimmed);
        } else if let Some(rest) = line.strip_prefix('[') {
            let header = rest.split([';', '#']).next().unwrap_or_default().trim_end();
            let name = header.strip_suffix(']').ok_or_else(bad)?;
            if name.contains(']') || sections.iter().any(|(n, _)| n == name) {
                return Err(bad());
            }
            sections.push((name.to_string(), Vec::new()));
        } else {
            let at = line.find(['=', ':']).ok_or_else(bad)?;
            let key = line[..at].trim().to_lowercase();
            let (_, keys) = sections.last_mut().ok_or_else(bad)?;
            if keys.iter().any(|(k, _)| *k == key) {
                return Err(bad());
            }
            keys.push((key, line[at + 1..].trim().to_string()));
        }
    }
    Ok(sections)
}

fn ini_edits(file: &str, before: &str, after: &str, beside: &Beside) -> Result<Edits, String> {
    let (mut old, new) = (ini(before)?, ini(after)?);
    let mut edits = Vec::new();
    if let Some(env) = left_behind(&old, &new) {
        edits.push((Block, format!("no test command for {env}")));
    }
    // An env that changed only the versions in its name is judged as the one it was.
    for (from, to) in renamed(&old, &new) {
        for (name, _) in old.iter_mut().filter(|(name, _)| *name == from) {
            *name = to.clone();
        }
        edits.push((Warn, format!("[{to}]")));
    }
    let find =
        |side: &[Section], name: &str| side.iter().find(|(n, _)| n == name).map(|(_, k)| k.clone());
    let mut names: Vec<&String> = old.iter().chain(&new).map(|(n, _)| n).collect();
    names.sort();
    names.dedup();
    for name in names {
        let (a, b) = (find(&old, name), find(&new, name));
        if a == b {
            continue;
        }
        if moves_versions(name, &old, &new) {
            edits.push((Warn, format!("[{name}]")));
            continue;
        }
        let kind = name.split(':').next().unwrap_or_default();
        let coverage = kind == "coverage" || file == ".coveragerc";
        let pytest = name == "pytest" || name == "tool:pytest";
        if let Some(moved) = beside.moved.as_ref().filter(|_| pytest) {
            edits.extend(moved.iter().cloned());
            continue;
        }
        // The first config with such a section wins, so an empty one switches the others off.
        if (pytest || (coverage && !beside.no_limit)) && a.is_some() != b.is_some() {
            edits.push((Block, format!("[{name}]")));
            continue;
        }
        let tox = kind == "testenv" || kind == "tox";
        // tox reads the first config that has its settings.
        let has_tox = old.iter().any(|(n, _)| n == "tox" || n.starts_with("tox:"));
        if tox && a.is_none() && beside.elsewhere && !has_tox {
            edits.push((Block, format!("[{name}]")));
            continue;
        }
        // setup.cfg's other sections were never protected (ADR 0026).
        if file == "setup.cfg" && !(pytest || coverage || tox || name == "options.entry_points") {
            continue;
        }
        let used = [before, after]
            .iter()
            .any(|t| t.contains(&format!("{{[{name}]")));
        if !(pytest || coverage || tox) && !used && lint_section(name) {
            // `[flake8] output-file` could name a test file, which the report would replace.
            let (a, b) = (a.unwrap_or_default(), b.unwrap_or_default());
            for (key, _, new) in changed_keys(&a, &b) {
                if new.is_some() && (key.contains("output") || key.contains("report")) {
                    let level = match new.is_some_and(names_tests) {
                        true => Block,
                        false => Warn,
                    };
                    edits.push((level, format!("[{name}] {key}")));
                }
            }
            continue;
        }
        if a.is_some() != b.is_some() {
            edits.push((Warn, format!("[{name}]")));
        }
        let env = Env {
            // In a new file there is nothing to replace.
            replaces_tests: !before.is_empty() && replaces_tests(name, before),
            used,
            shared: !tox,
            picks_envs: kind.starts_with("gh"),
            old: a.clone().unwrap_or_default(),
            new: b.clone().unwrap_or_default(),
        };
        for (key, x, y) in changed_keys(&env.old, &env.new) {
            let level = match key.as_str() {
                _ if pytest => pytest_key(&key, x, y),
                _ if coverage => coverage_key(&key, x, y),
                "pytest11" if name == "options.entry_points" => Block,
                _ if name == "options.entry_points" => Pass,
                "minversion" | "isolated_build" | "toxworkdir" if kind == "tox" => Pass,
                _ => env.key(&key, x, y),
            };
            edits.push((level, format!("[{name}] {key}")));
        }
    }
    Ok(edits)
}

type Pair<'a> = (String, Option<&'a str>, Option<&'a str>);

fn changed_keys<'a>(old: &'a [(String, String)], new: &'a [(String, String)]) -> Vec<Pair<'a>> {
    let get = |side: &'a [(String, String)], key: &str| {
        side.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    };
    let mut keys: Vec<&String> = old.iter().chain(new).map(|(k, _)| k).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .map(|k| (k.clone(), get(old, k), get(new, k)))
        .filter(|(_, a, b)| a != b)
        .collect()
}

/// Settings of tools that don't run tests.
fn lint_section(name: &str) -> bool {
    let tool = name.split([':', '-']).next().unwrap_or_default();
    [
        "flake8",
        "isort",
        "pycodestyle",
        "pep8",
        "pydocstyle",
        "mypy",
        "pylint",
        "doc8",
        "codespell",
        "bandit",
        "yapf",
        "rstcheck",
    ]
    .contains(&tool)
        || name == "check-manifest"
}

/// Whether a new `commands` in this tox env can take the place of the test run it had from
/// `[testenv]`: a Python factor (`py39`, `py{39,310}`), or a name the file already uses.
fn replaces_tests(section: &str, before: &str) -> bool {
    let Some(name) = section.strip_prefix("testenv:") else {
        return true;
    };
    ["py2", "py3", "pypy", "{"].iter().any(|p| name.contains(p)) || before.contains(name)
}

/// Whether a section for a lint tool under some Python versions (`[testenv:{py39-,py310-}mypy]`)
/// came or went only because the versions in its name changed: its settings are the same.
fn moves_versions(name: &str, old: &[Section], new: &[Section]) -> bool {
    // After the braces, so that every env the name stands for ends in the tool.
    let tool = |name: &str| {
        let rest = name.strip_prefix("testenv:{")?;
        let (versions, tool) = rest.split_once('}')?;
        // Another factor (`ci-`) can take over an env that ran the tests.
        let version = |f: &str| {
            let f = f.trim().trim_end_matches('-');
            let number = f.strip_prefix("pypy").or(f.strip_prefix("py"));
            number.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        };
        (versions.split(',').all(version) && !tool.contains(['{', ',']) && lint_envs(tool))
            .then(|| tool.to_string())
    };
    let missing = |(n, _): &&Section, side: &[Section]| !side.iter().any(|(o, _)| o == n);
    let gone: Vec<_> = old.iter().filter(|s| missing(s, new)).collect();
    let came: Vec<_> = new.iter().filter(|s| missing(s, old)).collect();
    let twin = |(a, keys): &Section, others: &[&Section]| {
        a == name
            && tool(a).is_some()
            && no_tests(keys)
            && others.iter().any(|(b, k)| tool(b) == tool(a) && k == keys)
    };
    gone.iter().any(|s| twin(s, &came)) || came.iter().any(|s| twin(s, &gone))
}

/// The tox envs a name with choices stands for: `py3{12,13}-{tests,lint}`.
fn envs(name: &str) -> Vec<String> {
    let Some((start, rest)) = name.split_once('{') else {
        return vec![name.to_string()];
    };
    let Some((choices, end)) = rest.split_once('}') else {
        return vec![name.to_string()];
    };
    let ends = envs(end);
    // `{10-14}` is a range.
    let range = |c: &str| -> Option<Vec<String>> {
        let (from, to) = c.split_once('-')?;
        let (from, to) = (from.parse::<u8>().ok()?, to.parse::<u8>().ok()?);
        Some(
            (from.min(to)..=from.max(to))
                .map(|n| n.to_string())
                .collect(),
        )
    };
    let all = choices.split(',').map(str::trim);
    let all = all.flat_map(|c| range(c).unwrap_or_else(|| vec![c.to_string()]));
    // More than any real list has: too many to look through.
    all.take(100)
        .flat_map(|c| {
            ends.iter()
                .take(1000)
                .map(move |e| format!("{start}{c}{e}"))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The names in a list of tox envs, or of factors before a command. A comma inside braces is a
/// choice, any other one ends a name.
fn env_names(list: &str) -> Vec<String> {
    let mut depth = 0;
    let list: String = list
        .chars()
        .map(|c| {
            depth += i32::from(c == '{') - i32::from(c == '}');
            if c == ',' && depth == 0 { ' ' } else { c }
        })
        .collect();
    list.split_whitespace().flat_map(envs).collect()
}

/// The envs a plain `tox` runs.
fn env_list(sections: &[Section]) -> Vec<String> {
    let tox = sections
        .iter()
        .find(|(name, _)| name == "tox" || name == "tox:tox");
    let list = tox.and_then(|(_, keys)| {
        let list = keys.iter().find(|(k, _)| k == "envlist" || k == "env_list");
        list.map(|(_, v)| env_names(v))
    });
    list.unwrap_or_default()
}

/// The envs that `[gh-actions]` (`3.12: py312`) or `[gh]` (`3.12 = py312`) runs in CI.
fn ci_envs(sections: &[Section]) -> Vec<String> {
    let maps = sections.iter().filter(|(name, _)| name.starts_with("gh"));
    let maps = maps.flat_map(|(_, keys)| keys.iter().filter(|(k, _)| k == "python"));
    maps.flat_map(|(_, v)| v.lines())
        .filter_map(|l| l.split_once([':', '=']))
        .flat_map(|(_, envs)| env_names(envs))
        .collect()
}

/// The commands tox runs in `env`, by the factors before them (`py311: pytest`). `None` when the
/// env takes its settings from one this doesn't follow (`base`).
fn env_commands(sections: &[Section], env: &str) -> Option<Vec<String>> {
    let own = sections.iter().find(|(name, _)| {
        let names = name.strip_prefix("testenv:").map(env_names);
        names.is_some_and(|names| names.iter().any(|n| n == env))
    });
    let shared = sections.iter().find(|(name, _)| name == "testenv");
    let get = |section: Option<&Section>, key: &str| {
        let found = section.and_then(|(_, keys)| keys.iter().find(|(k, _)| k == key));
        found.map(|(_, v)| v.clone())
    };
    if get(own, "base").or(get(shared, "base")).is_some() {
        return None;
    }
    let mut all = Vec::new();
    for key in ["commands_pre", "commands", "commands_post"] {
        let mut lines = commands(&get(own, key).or(get(shared, key)).unwrap_or_default());
        // `{[base]commands}`: another section's, at most a few steps away.
        for _ in 0..5 {
            lines = lines
                .iter()
                .filter_map(|line| for_env(line, env))
                .flat_map(|line| {
                    let there = line.strip_prefix("{[").and_then(|l| l.strip_suffix('}'));
                    let there = there.and_then(|l| l.split_once(']'));
                    let value = there.and_then(|(section, key)| {
                        get(sections.iter().find(|(name, _)| name == section), key)
                    });
                    value.map_or(vec![line.clone()], |v| commands(&v))
                })
                .collect();
        }
        all.extend(lines);
    }
    Some(all)
}

/// The command without its factors, or `None` when they leave this env out.
fn for_env(line: &str, env: &str) -> Option<String> {
    let line = line.trim();
    let factors = line.split_once(':').filter(|(factors, rest)| {
        let plain = |c: char| c.is_ascii_alphanumeric() || "_.-,!{}".contains(c);
        rest.starts_with([' ', '\t']) && factors.replace(", ", ",").chars().all(plain)
    });
    let Some((factors, command)) = factors else {
        return Some(line.to_string());
    };
    let command = command.trim().to_string();
    // An open range (`py3{10-}`), which `envs` doesn't read.
    if factors.contains("{-") || factors.contains("-}") {
        return Some(command);
    }
    let has = |factor: &str| match factor.strip_prefix('!') {
        Some(factor) => !env.split('-').any(|f| f == factor),
        None => env.split('-').any(|f| f == factor),
    };
    let mut names = env_names(factors).into_iter();
    names
        .any(|name| name == env || name.split('-').all(has))
        .then_some(command)
}

/// The tox env that now runs in place of one that ran the tests, and has no test command itself:
/// the command stayed behind under the old name (`py311: pytest`), so tox passes without a test.
fn left_behind(old: &[Section], new: &[Section]) -> Option<String> {
    // Reporting on a test run isn't one.
    let runs = |line: &String| {
        let mut words = line.split_whitespace().skip_while(|w| *w != "coverage");
        let reports = words.nth(1).is_some_and(|w| w != "run");
        command(line) == Command::Tests && tests(line) && !reports
    };
    let ran = |env: &String| env_commands(old, env).filter(|all| all.iter().any(runs));
    let idle = |env: &String, before: &[String]| {
        env_commands(new, env).is_some_and(|all| {
            // A command the old env didn't have may run the tests in its own way.
            let other = |c: &String| command(c) >= Command::Unknown && !before.contains(c);
            !all.iter().any(|c| runs(c) || other(c))
        })
    };
    [(env_list(old), env_list(new)), (ci_envs(old), ci_envs(new))]
        .into_iter()
        .find_map(|(was, now)| {
            let gone: Vec<&String> = was.iter().filter(|e| !now.contains(e)).collect();
            let came: Vec<&String> = now.iter().filter(|e| !was.contains(e)).collect();
            let replaced = gone.iter().find_map(|a| {
                let before = ran(a)?;
                let twin =
                    |b: &&&String| without_versions(a) == without_versions(b) && idle(b, &before);
                came.iter().find(twin).map(|b| b.to_string())
            });
            replaced.or_else(|| {
                // Or no env that is left runs any.
                let before: Vec<String> = was.iter().filter_map(ran).flatten().collect();
                let none = !gone.is_empty() && !before.is_empty() && !now.is_empty();
                (none && now.iter().all(|e| idle(e, &before))).then(|| now.join(", "))
            })
        })
}

/// The sections for tox envs whose name changed only in its versions, old and new, when every
/// env that tox still runs keeps the section it had.
fn renamed(old: &[Section], new: &[Section]) -> Vec<(String, String)> {
    let only = |side: &[Section], other: &[Section]| -> Vec<String> {
        let names = side.iter().map(|(name, _)| name);
        let gone =
            names.filter(|n| n.starts_with("testenv:") && !other.iter().any(|(o, _)| o == *n));
        gone.cloned().collect()
    };
    let versions = |name: &str| {
        let mut all: Vec<String> = envs(name).iter().map(|e| without_versions(e)).collect();
        all.sort();
        all.dedup();
        all
    };
    let runs = env_list(new);
    if runs.is_empty() {
        return Vec::new();
    }
    let (gone, came) = (only(old, new), only(new, old));
    // What still asks for the old name (`tox -e py311-x` in CI) gets `[testenv]`, which is no
    // loss when that runs tests.
    let keys = |side: &[Section], name: &str| -> Vec<(String, String)> {
        let found = side.iter().find(|(n, _)| n == name);
        found.map(|(_, keys)| keys.clone()).unwrap_or_default()
    };
    let falls_back = keys(new, "testenv")
        .iter()
        .any(|(k, v)| k == "commands" && commands(v).iter().any(|c| command(c) == Command::Tests));
    let twin = |a: &String| {
        if !falls_back && !no_tests(&keys(old, a)) {
            return None;
        }
        let mut twins = came.iter().filter(|b| versions(a) == versions(b));
        let (b, others) = (twins.next()?, twins.next());
        let same = gone.iter().filter(|g| versions(g) == versions(b)).count() == 1;
        let kept = envs(&a["testenv:".len()..])
            .iter()
            .filter(|env| runs.contains(env))
            .all(|env| envs(&b["testenv:".len()..]).contains(env));
        (others.is_none() && same && kept).then(|| (a.clone(), b.clone()))
    };
    gone.iter().filter_map(twin).collect()
}

/// Whether a tox env has commands of its own and none runs tests. `{[base]cmds}` stands for
/// commands that are written elsewhere, and `{posargs}` for any.
fn no_tests(keys: &[(String, String)]) -> bool {
    let tests = |c: &String| {
        let own = c.trim_start_matches(['-', '!', ' ']);
        command(c) == Command::Tests || c.contains("{[") || own.starts_with('{')
    };
    keys.iter().any(|(k, _)| k == "commands")
        && keys
            .iter()
            .filter(|(k, _)| k.starts_with("command"))
            .all(|(_, v)| !commands(v).iter().any(tests))
}

/// One tox env, or any other section that tox envs may read.
struct Env {
    replaces_tests: bool,
    /// Another section reads this one (`{[testenv:docs]deps}`).
    used: bool,
    /// Not a tox env itself, only a section envs can read (`{[base]cmd}`).
    shared: bool,
    /// `[gh-actions]` and `[gh]`: which envs each Python version runs in CI.
    picks_envs: bool,
    old: Vec<(String, String)>,
    new: Vec<(String, String)>,
}

impl Env {
    /// It has commands of its own on both sides, all of tools that don't run tests.
    fn lint_only(&self) -> bool {
        let harmless = |side: &[(String, String)]| {
            side.iter().any(|(k, _)| k == "commands")
                && side
                    .iter()
                    .filter(|(k, _)| k.starts_with("command"))
                    .all(|(_, v)| commands(v).iter().all(|c| command(c) == Command::Harmless))
        };
        !self.used && harmless(&self.old) && harmless(&self.new)
    }

    /// It runs no tests, before if it was there and now.
    fn runs_no_tests(&self) -> bool {
        (self.old.is_empty() || no_tests(&self.old)) && no_tests(&self.new)
    }

    fn key(&self, key: &str, old: Option<&str>, new: Option<&str>) -> Level {
        match key {
            "description" | "allowlist_externals" | "whitelist_externals" => Pass,
            "commands" | "commands_pre" | "commands_post" | "command" => match (old, new) {
                (None, Some(_)) if self.replaces_tests => Block,
                (None, _) => script(old, new, true).max(Warn),
                _ => script(old, Some(new.unwrap_or_default()), true),
            },
            "ignore_outcome" | "ignore_errors" => allows_failure(new),
            // Whether tox installs the package itself. Only a run of the tests can miss it.
            "skip_install" if self.runs_no_tests() => Warn,
            _ if self.lint_only() => Pass,
            // `base` swaps in another env's commands; tox leaves out an env of another `platform`.
            "changedir" | "change_dir" | "base" | "platform" => Block,
            // A section other envs read: any key can hold their test command.
            _ if self.shared && [old, new].into_iter().flatten().any(tests) => Block,
            _ if self.picks_envs => {
                value("envlist", old.unwrap_or_default(), new.unwrap_or_default())
            }
            _ => value(key, old.unwrap_or_default(), new.unwrap_or_default()),
        }
    }
}

/// A pytest setting. Most pick, skip or fail tests, so only known harmless ones don't block.
fn pytest_key(key: &str, old: Option<&str>, new: Option<&str>) -> Level {
    match key {
        "filterwarnings" => filters(old.unwrap_or_default(), new.unwrap_or_default()),
        "addopts" => addopts(old.unwrap_or_default(), new.unwrap_or_default()),
        // One more place or name to find tests in, or no limit at all.
        "testpaths" | "norecursedirs" if new.is_none() => Warn,
        "testpaths" if old.is_some_and(|o| gains(o, new)) => Warn,
        "python_files" if gains(old.unwrap_or("test_*.py *_test.py"), new) => Warn,
        "python_classes" if gains(old.unwrap_or("Test"), new) => Warn,
        "python_functions" if gains(old.unwrap_or("test"), new) => Warn,
        "norecursedirs" if new.is_some_and(|n| gains(n, old)) => Warn,
        // Stricter, or async tests that were skipped now run.
        "xfail_strict" | "strict" | "strict_xfail" | "strict_markers" | "strict_config"
            if new.is_some_and(|v| v.eq_ignore_ascii_case("true")) =>
        {
            Warn
        }
        "asyncio_mode" if new == Some("auto") => Warn,
        // A test that takes too long fails.
        "timeout" | "timeout_method" | "faulthandler_timeout" => Warn,
        // pytest empties its log file at the start, which could be a test.
        _ if key.starts_with("log_file") => Block,
        "minversion" | "console_output_style" | "cache_dir" => Pass,
        _ if key.starts_with("log_")
            || key.starts_with("junit_")
            || key.starts_with("verbosity_") =>
        {
            Pass
        }
        "markers" | "asyncio_default_fixture_loop_scope" | "asyncio_default_test_loop_scope" => {
            Warn
        }
        _ => Block,
    }
}

/// The keys and values pytest reads from a config (`python::CONFIGS`), and where in it they
/// stand. `None` if pytest looks on in the next file.
fn pytest_settings(name: &str, text: &str) -> Result<Option<Section>, String> {
    if !name.ends_with(".toml") {
        let section = if name == "setup.cfg" {
            "tool:pytest"
        } else {
            "pytest"
        };
        let found = ini(text)?.into_iter().find(|(n, _)| n == section);
        // pytest stops at a pytest.ini even without the section.
        let always = name.ends_with("pytest.ini");
        return Ok(found.or(always.then(|| (section.to_string(), Vec::new()))));
    }
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| e.message().to_string())?;
    let table = toml::Value::Table(table);
    let old_style = table.get("tool").and_then(|t| t.get("pytest"));
    let (place, value) = match (name, old_style.and_then(|p| p.get("ini_options"))) {
        ("pyproject.toml", Some(options)) => {
            if old_style
                .and_then(|p| p.as_table())
                .is_some_and(|p| p.len() > 1)
            {
                return Err("pytest refuses `ini_options` beside other settings".to_string());
            }
            ("tool.pytest.ini_options", Some(options))
        }
        ("pyproject.toml", None) => ("tool.pytest", old_style),
        _ => ("pytest", table.get("pytest")),
    };
    let Some(value) = value else {
        let always = name != "pyproject.toml";
        return Ok(always.then(|| (place.to_string(), Vec::new())));
    };
    let show = |(key, value): (&String, &toml::Value)| {
        let items = value.as_array().map(|items| {
            let texts: Option<Vec<&str>> = items.iter().map(|i| i.as_str()).collect();
            texts.map(|t| t.join("\n"))
        });
        let text = match value {
            toml::Value::String(s) => Some(s.clone()),
            toml::Value::Boolean(on) => Some(on.to_string()),
            toml::Value::Integer(n) => Some(n.to_string()),
            _ => items.flatten(),
        };
        text.map(|t| (key.clone(), t))
            .ok_or(format!("`{key}` can't be read"))
    };
    let keys = value
        .as_table()
        .ok_or("its pytest settings aren't a table")?;
    let keys: Result<Vec<_>, String> = keys.iter().map(show).collect();
    Ok(Some((place.to_string(), keys?)))
}

/// Whether a config holds nothing but pytest's settings, or isn't there.
fn only_pytest(name: &str, text: Option<&str>) -> bool {
    let Some(text) = text else {
        return crate::python::CONFIGS.contains(&name);
    };
    match name {
        "pytest.toml" | ".pytest.toml" => true,
        "tox.ini" | "pytest.ini" | ".pytest.ini" => {
            ini(text).is_ok_and(|all| all.iter().all(|(section, _)| section == "pytest"))
        }
        _ => false,
    }
}

/// The edits from one side's pytest settings to the other's.
fn compare_pytest(old: &Section, new: &Section) -> Edits {
    // An ini file splits a list at spaces or lines, whatever pytest reads the key as.
    let same = |a: Option<&str>, b: Option<&str>| match (a, b) {
        (Some(a), Some(b)) => a.split_whitespace().eq(b.split_whitespace()),
        _ => false,
    };
    // pytest 9's `strict` sets the others.
    let strict = new.1.iter().any(|(k, v)| k == "strict" && v == "true");
    let covered = |key: &str, b: Option<&str>| {
        let others = [
            "xfail_strict",
            "strict_xfail",
            "strict_markers",
            "strict_config",
        ];
        strict && b.is_none() && others.contains(&key)
    };
    changed_keys(&old.1, &new.1)
        .into_iter()
        .filter(|(key, a, b)| !same(*a, *b) && !covered(key, *b))
        .map(|(key, a, b)| (pytest_key(&key, a, b), format!("[pytest] {key}")))
        .collect()
}

fn pytest_edits(name: &str, before: &str, after: &str) -> Result<Edits, String> {
    let none = || ("pytest".to_string(), Vec::new());
    let old = pytest_settings(name, before)?.unwrap_or_else(none);
    Ok(compare_pytest(
        &old,
        &pytest_settings(name, after)?.unwrap_or_else(none),
    ))
}

/// The config that pytest reads its settings from for tests in `folder`, by name, and those.
pub(crate) fn pytest_read(
    folder: &str,
    files: &[ChangedFile],
    side: fn(&ChangedFile) -> Option<&String>,
) -> Result<Option<(&'static str, Section)>, String> {
    for name in crate::python::CONFIGS {
        let path = format!("{folder}/{name}");
        let file = files
            .iter()
            .find(|f| f.path == path.trim_start_matches('/'));
        if let Some(text) = file.and_then(side)
            && let Some(settings) = pytest_settings(name, &text.replace("\r\n", "\n"))?
        {
            return Ok(Some((name, settings)));
        }
    }
    Ok(None)
}

/// The edits to pytest's settings when the config pytest reads for `path`'s folder is another
/// one than before (`pytest.ini` moved into `pyproject.toml`). `None` if it's the same one, or
/// if that can't be told: then each file is judged alone.
fn moved_pytest(path: &str, files: &[ChangedFile]) -> Option<Edits> {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    if !crate::python::CONFIGS.contains(&name) {
        return None;
    }
    let (old, new) = (
        pytest_read(folder, files, |f| f.before.as_ref()).ok()?,
        pytest_read(folder, files, |f| f.after.as_ref()).ok()?,
    );
    let none = || ("", (String::new(), Vec::new()));
    match (&old, &new) {
        (Some((a, (old, _))), Some((b, (new, _)))) if (a, old) == (b, new) => return None,
        (Some(_), Some(_)) => {}
        // Below the root, a first config takes over from the one in a folder above.
        _ if !folder.is_empty() => return None,
        (None, None) => return None,
        _ => {}
    }
    let (old, new) = (old.unwrap_or_else(none).1, new.unwrap_or_else(none).1);
    // Never silent: an older pytest doesn't read every one of these files.
    let mut edits = vec![(Warn, "the file pytest reads its settings from".to_string())];
    edits.extend(compare_pytest(&old, &new));
    Some(edits)
}

/// Whether a list setting still has every value it had, and at least one.
fn gains(old: &str, new: Option<&str>) -> bool {
    let new: Vec<&str> = new.unwrap_or_default().split_whitespace().collect();
    let mut old = old.split_whitespace().peekable();
    old.peek().is_some() && old.all(|o| new.contains(&o))
}

/// pytest's `filterwarnings`, one filter a line, where the last match wins. An `error` more or an
/// filter of another action less makes the tests stricter, and a filter for one message (`narrow`)
/// is quieter output where no warning is an error (ADR 0060). Any other edit blocks: beside an
/// `error`, a new `ignore` hides a failure.
fn filters(old: &str, new: &str) -> Level {
    let lines = |s: &str| -> Vec<String> {
        let lines = s.lines().map(str::trim).filter(|l| !l.is_empty());
        lines.map(str::to_string).collect()
    };
    // Python takes the start of a word for it: `err::UserWarning`.
    let error = |filter: &String| {
        let action = filter.split(':').next().unwrap_or_default().trim();
        !action.is_empty() && "error".starts_with(action)
    };
    // pytest imports the module of `error::module.Name` before any test runs.
    let imports = |filter: &String| {
        let category = filter.split(':').nth(2).unwrap_or_default().trim();
        category.contains('.') && !category.starts_with("pytest.")
    };
    let (removed, added, moved) = diff(&lines(old), &lines(new));
    let fails = lines(new).iter().any(error);
    let fine = |f: &String| (error(f) || !fails && narrow(f)) && !imports(f);
    match !moved && !removed.iter().any(error) && added.iter().all(fine) {
        true => Warn,
        false => Block,
    }
}

/// Whether a warning filter names one message: at least eight letters before the pattern opens
/// up. Not what pytest itself says (`cannot collect`), nor a coroutine never awaited, since
/// those warnings are how a test that doesn't run is noticed.
fn narrow(filter: &str) -> bool {
    let mut parts = filter.split(':').map(str::trim);
    let action = parts.next().unwrap_or_default();
    let message = parts.next().unwrap_or_default().to_lowercase();
    let own = ["pytest", "RuntimeWarning"];
    let category = parts.next().unwrap_or_default();
    let quiet = ["await", "coroutine", "collect"];
    if !matches!(action, "ignore" | "default" | "once" | "module" | "always")
        || own.iter().any(|c| category.starts_with(c))
        || quiet.iter().any(|w| message.contains(w))
        || message.contains('|')
    {
        return false;
    }
    let message = message.strip_prefix(".*").unwrap_or(&message);
    let mut literal = String::new();
    let mut chars = message.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek().is_some_and(|n| !n.is_ascii_alphanumeric()) => {
                literal.extend(chars.next());
            }
            // What comes before one of these may be there or not.
            '*' | '?' | '{' => {
                literal.pop();
                break;
            }
            '\\' | '(' | '[' | '+' | '^' | '$' => break,
            c => literal.push(c),
        }
    }
    literal.chars().filter(|c| c.is_alphabetic()).count() >= 8
}

/// A command line's words. `None` if a quote isn't closed.
pub(crate) fn argv(line: &str) -> Option<Vec<String>> {
    let (mut all, mut word, mut quote) = (Vec::new(), None::<String>, None);
    for c in line.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            (None, c) if c.is_whitespace() => all.extend(word.take()),
            _ => word.get_or_insert_default().push(c),
        }
    }
    all.extend(word);
    quote.is_none().then_some(all)
}

/// pytest options whose value may stand after a space.
pub(crate) const TAKES_VALUE: &[&str] = &[
    "-n",
    "-W",
    "-p",
    "-k",
    "-m",
    "-c",
    "-o",
    "--tb",
    "--color",
    "--dist",
    "--durations",
    "--timeout",
    "--ignore",
    "--ignore-glob",
    "--deselect",
    "--cov",
    "--cov-report",
    "--rootdir",
    "--maxfail",
    "--reruns",
    "--junitxml",
    "--junit-xml",
];

/// Whether a change to pytest's options (`addopts`) can't leave out a test or hide a failure:
/// every option that came or went only says how the run is shown, spread out or timed.
fn same_run(old: &[String], new: &[String]) -> bool {
    // `-n auto` is one option, and `--tb short` is `--tb=short`.
    let options = |words: &[String]| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for word in words {
            let takes_next = |o: &&mut String| {
                // `--cov` may have a value or none.
                TAKES_VALUE.contains(&o.as_str()) && !(o.starts_with("--") && word.starts_with('-'))
            };
            match out.last_mut().filter(takes_next) {
                Some(option) if option.starts_with("--") => *option = format!("{option}={word}"),
                Some(option) => *option = format!("{option} {word}"),
                None => out.push(word.clone()),
            }
        }
        out
    };
    let new = options(new);
    let (removed, added, moved) = diff(&options(old), &new);
    // Of these the last one counts, or each builds on the one before.
    let in_order = |o: &String| {
        ["-k", "-m", "-W", "-o", "-p", "-c"]
            .iter()
            .any(|i| o.starts_with(i))
    };
    let moved = moved && new.iter().any(in_order);
    // One more folder or file is only more tests when some were named already.
    let word = |w: &str| {
        !w.starts_with('-')
            && w.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-./".contains(c))
    };
    let path = |w: &str| word(w) && (w.contains('/') || w.ends_with(".py"));
    let named = (0..old.len()).any(|i| {
        let value = i > 0
            && (TAKES_VALUE.contains(&old[i - 1].as_str())
                || old[i - 1].starts_with("--") && !old[i - 1].contains('='));
        word(&old[i]) && !value
    });
    // The config may turn warnings into errors.
    let stricter = |filter: &str| filters("error", &format!("error\n{filter}")) == Warn;
    let shell = |option: &String| option.contains(['|', ';', '&', '<', '>', '`', '$', '\n']);
    let shows = |option: &String| {
        let (name, value) = option.split_once(['=', ' ']).unwrap_or((option, ""));
        let only = |prefix: &str, chars: &str| {
            name.strip_prefix(prefix)
                .is_some_and(|rest| rest.chars().all(|c| chars.contains(c)))
        };
        match name {
            "--color" | "--tb" | "--strict" | "--strict-markers" | "--strict-config"
            | "--durations" | "--durations-min" | "--verbose" | "--quiet" | "--showlocals"
            | "-l" | "--no-header" | "--dist" | "--numprocesses" | "--timeout"
            | "--timeout-method" | "--cov-branch" | "--cov-context" | "{posargs}" | "{args}"
            | "--import-mode" => true,
            // They write files, which could be a test.
            "--cov-report" => {
                !value.contains(':') || (!names_tests(value) && !value.contains(".py"))
            }
            "--junitxml" | "--junit-xml" => value.ends_with(".xml"),
            _ => {
                only("-v", "v")
                    || only("-q", "q")
                    || (name.len() > 2 && only("-r", "fEsxXpPwaAN"))
                    || (name == "-n" || name.starts_with("-n"))
                        && matches!(&option[2..].trim_start(), v if matches!(*v, "auto" | "logical")
                            || v.parse::<u8>().is_ok())
            }
        }
    };
    let limited = old.iter().any(|o| o.starts_with("--cov-fail-under"));
    let more = |option: &String| {
        let (name, value) = option.split_once(['=', ' ']).unwrap_or((option, ""));
        match name {
            "--cov" => !limited,
            "--doctest-modules" => true,
            "-W" => stricter(value),
            _ if name.starts_with("-W") => stricter(&option[2..]),
            _ => named && path(option),
        }
    };
    let measures = !limited && new.iter().any(|o| o == "--cov" || o.starts_with("--cov="));
    let less = |option: &String| {
        (measures && option.starts_with("--cov="))
            // The run no longer stops at a failure, or leaves these out.
            || matches!(option.as_str(), "-x" | "--exitfirst")
            || ["--maxfail=", "--ignore=", "--ignore-glob=", "--deselect="]
                .iter()
                .any(|o| option.starts_with(o))
    };
    !moved
        && removed.iter().all(|o| shows(o) || less(o))
        && added.iter().all(|o| (shows(o) || more(o)) && !shell(o))
}

/// Whether two command lines run the same tests: only pytest options that can't leave one out
/// (`same_run`), the versions they name, or a place for more arguments (`{posargs}`) differ.
fn same_command(old: &str, new: &str) -> bool {
    let (Some(old_words), Some(new_words)) = (argv(old), argv(new)) else {
        return false;
    };
    let rest = |words: &[String]| -> Vec<String> {
        let more = |w: &&String| !matches!(w.as_str(), "{posargs}" | "{args}");
        words.iter().filter(more).cloned().collect()
    };
    // A version in `-k "not 3.9"` or `--ignore=tests/py39` picks tests; in an `if` it decides
    // whether what follows runs.
    let picks = |line: &str| {
        let options = [
            "-k", "-m ", "select", "ignore", "skip", "exclude", "pattern", "==",
        ];
        options.iter().any(|o| line.contains(o))
            // `tests/py39`, and tox's `py39: pytest`.
            || line.contains(": ")
            || line
                .split_whitespace()
                .any(|w| w.contains(['/', '\\']) && without_versions(w) != w)
            || !runs_a_program(line)
    };
    if rest(&old_words) == rest(&new_words)
        || (!picks(old) && !picks(new) && without_versions(old) == without_versions(new))
    {
        return true;
    }
    let runner = |words: &[String]| {
        let pytest = |w: &String| matches!(w.rsplit('/').next(), Some("pytest" | "py.test"));
        words.iter().position(pytest)
    };
    match (runner(&old_words), runner(&new_words)) {
        (Some(i), Some(j)) if old_words[..i] == new_words[..j] => {
            same_run(&old_words[i + 1..], &new_words[j + 1..])
        }
        _ => false,
    }
}

/// The text with the versions of Python, PyPy and Django in it left open: `3.12`, `python3.12`,
/// `py312`, `pypy3.11`, `cp312`, `dj52`, `django5.2`.
fn without_versions(text: &str) -> String {
    let word = |w: &str| -> String {
        let name = w.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        let number = &w[name.len()..];
        // shortcut: no Python after 3.16 counts as one, raise it when 3.17 is out
        let minor = number.strip_prefix("3.").or(number.strip_prefix('3'));
        let known = |m: &str| m.is_empty() || m.parse::<u8>().is_ok_and(|m| m <= 16);
        let python = number.starts_with("3.") && minor.is_some_and(|m| !m.is_empty() && known(m));
        match name.to_lowercase().as_str() {
            "" if python => "#".to_string(),
            "py" | "pypy" | "python" | "cp" if minor.is_some_and(known) => format!("{name}#"),
            "dj" | "django" if !number.is_empty() => format!("{name}#"),
            _ => w.to_string(),
        }
    };
    let splits = |c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '_';
    let mut out = String::new();
    for part in text.split_inclusive(splits) {
        let bare = part.trim_end_matches(splits);
        out.push_str(&word(bare));
        out.push_str(&part[bare.len()..]);
    }
    out
}

/// A command that only runs a program: nothing that steers the script around it (`if`, `cd`,
/// `export`), and no part of a longer text such as an inline Python script.
fn runs_a_program(line: &str) -> bool {
    let steers = [
        "if", "then", "elif", "else", "fi", "for", "while", "until", "do", "done", "case", "esac",
        "function", "return", "break", "continue", "cd", "pushd", "popd", "export", "set", "shopt",
        "source", ".", "eval", "read", "declare", "local", "readonly", "typeset", "hash", "enable",
        "builtin", "command", "env", "wait", "true", "false", ":", "raise", "import", "from",
        "def", "class", "with", "try:", "except", "pass", "del", "assert", "yield", "call", "goto",
        "setlocal", "shift", "test", "[", "[[", "!", "exit", "logout", "install", "git", "busybox",
        "umask",
    ];
    let first = line.split_whitespace().next().unwrap_or_default();
    let named = |c: char| c.is_ascii_alphanumeric() || "_-./{}:".contains(c);
    plain_command(
        &line
            .replace("${{", "")
            .replace("{envpython}", "")
            .replace("}}", ""),
    ) && !line.starts_with([' ', '\t'])
        && first.chars().all(named)
        // PowerShell's own: `Set-Alias`, `Remove-Item`.
        && !(first.contains('-') && first.starts_with(|c: char| c.is_ascii_uppercase()))
        && !steers.contains(&first.to_lowercase().as_str())
        && line.split_whitespace().nth(1) != Some("=")
        && !line.ends_with([',', ':', '\\'])
        && !line.contains("$GITHUB_")
}

/// Whether a command line starts a known test runner, and pytest gets only options known not to
/// write files: `perl -i tests/test_pay.py` runs none, and `--snapshot-update` rewrites what the
/// tests expect.
fn only_reads(line: &str) -> bool {
    let words = argv(line).unwrap_or_default();
    let name = |w: &String| w.rsplit('/').next().unwrap_or_default().to_string();
    let runners = [
        "pytest",
        "py.test",
        "tox",
        "nox",
        "unittest",
        "hatch",
        "pdm",
        "poe",
        "make",
        "just",
        "task",
        "manage.py",
    ];
    // Only what starts it may stand before it, and those tools' options.
    let launchers = [
        "python",
        "python3",
        "{envpython}",
        "coverage",
        "uv",
        "uvx",
        "poetry",
        "pipenv",
        "pixi",
        "rye",
        "conda",
        "mamba",
        "micromamba",
        "xvfb-run",
        "time",
        "run",
        "exec",
    ];
    let takes_a_value = [
        "--group",
        "--extra",
        "--with",
        "--from",
        "--python",
        "--package",
        "--project",
        "--directory",
        "--source",
        "--rcfile",
    ];
    let launches = |i: usize| {
        launchers.contains(&name(&words[i]).as_str())
            || i > 0
                && (words[i].starts_with('-') || takes_a_value.contains(&words[i - 1].as_str()))
    };
    let Some(at) = (0..words.len()).find(|i| !launches(*i)) else {
        return false;
    };
    let runner = name(&words[at]);
    // `python x.py pytest` runs `x.py`.
    let python = words[..at]
        .iter()
        .any(|w| ["python", "python3", "{envpython}", "coverage"].contains(&name(w).as_str()));
    if !runners.contains(&runner.as_str())
        || (python && runner != "manage.py" && words[at - 1] != "-m")
    {
        return false;
    }
    if !matches!(runner.as_str(), "pytest" | "py.test") {
        let writes = ["update", "regen", "write", "fix", "accept"];
        // `hatch run` and `pdm run` start any program too, which gets no test file.
        let file = |w: &String| w.contains(['/', '.']) && names_tests(w);
        return !writes.iter().any(|w| line.contains(w))
            && (["tox", "nox", "unittest"].contains(&runner.as_str())
                || !words[at..].iter().any(file));
    }
    let known = |option: &String| {
        let name = option.split('=').next().unwrap_or_default();
        !option.starts_with('-')
            || matches!(
                name,
                "-k" | "-m"
                    | "-x"
                    | "-s"
                    | "--exitfirst"
                    | "--maxfail"
                    | "--reruns"
                    | "--cov"
                    | "--cov-config"
            )
            || option == "-n"
            || same_run(&[], std::slice::from_ref(option))
    };
    words[at + 1..].iter().all(known)
}

/// The level of a changed `addopts`.
fn addopts(old: &str, new: &str) -> Level {
    match (argv(old), argv(new)) {
        (Some(a), Some(b)) if same_run(&a, &b) => Warn,
        _ => Block,
    }
}

fn coverage_key(key: &str, old: Option<&str>, new: Option<&str>) -> Level {
    let limit = |v: Option<&str>| v.unwrap_or("0").parse::<f64>().ok();
    match key {
        // A first limit, or a higher one.
        "fail_under" if new.is_some() && limit(new) >= limit(old) && limit(old).is_some() => Warn,
        // `coverage run` with no arguments runs `command_line`; the files could be a test.
        "fail_under" | "command_line" | "output" | "data_file" => Block,
        "show_missing" | "skip_covered" | "skip_empty" | "sort" | "directory" | "title"
        | "show_contexts" | "pretty_print" => Pass,
        _ => Warn,
    }
}

// --- TOML files (pyproject.toml, hatch.toml, pixi.toml) -------------------------------------

type Setting = (Vec<String>, toml::Value);

/// The protected settings of a TOML config as text to compare; empty when there are none.
pub fn toml_text(path: &str, text: &str) -> Result<String, String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let settings = toml_settings(name, text)?;
    Ok(settings.iter().map(|s| format!("{s:?}\n")).collect())
}

/// The settings in a pyproject.toml, hatch.toml or pixi.toml that decide how the tests run
/// (ADR 0026), as (path, value): pytest's, tox's and coverage's tables, the `pytest11` plugin
/// entry points, and the task runners' scripts.
fn toml_settings(name: &str, text: &str) -> Result<Vec<Setting>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| e.message().to_string())?;
    let mut all = Vec::new();
    flatten(&mut Vec::new(), &toml::Value::Table(table), &mut all);
    Ok(all
        .into_iter()
        .filter_map(|(mut path, value)| {
            // hatch.toml, pixi.toml and tox.toml hold at their top what pyproject.toml keeps in [tool.x].
            if let "hatch.toml" | "pixi.toml" | "tox.toml" = name {
                path.splice(0..0, ["tool".to_string(), name.replace(".toml", "")]);
            }
            let keys: Vec<&str> = path.iter().map(String::as_str).collect();
            let protected = match keys[..] {
                [
                    "tool",
                    "pytest" | "tox" | "poe" | "coverage" | "taskipy",
                    ..,
                ] => true,
                ["project", "entry-points", "pytest11", ..] => true,
                ["tool", "pdm" | "rye", "scripts", ..] => true,
                ["tool", "pixi", "tasks", ..] => true,
                ["tool", "pixi", "feature", _, "tasks", ..] => true,
                // Hatch envs hold dependencies too, which change often and never blocked.
                ["tool", "hatch", "envs", _, key, ..] => {
                    ["scripts", "env-vars", "extra-args", "default-args"].contains(&key)
                }
                _ => false,
            };
            protected.then_some((path, value))
        })
        .collect())
}

/// Every setting under `value` by its path. An empty table counts, since its header alone can
/// make a tool stop looking for its config elsewhere.
fn flatten(path: &mut Vec<String>, value: &toml::Value, out: &mut Vec<Setting>) {
    match value.as_table() {
        Some(table) if !table.is_empty() => {
            for (key, value) in table {
                path.push(key.clone());
                flatten(path, value, out);
                path.pop();
            }
        }
        _ => out.push((path.clone(), value.clone())),
    }
}

/// The commands in a tox or setup.cfg file. A `-` in front is tox's own mark for a failure that
/// doesn't count, and one of an env with `ignore_outcome` gets it too.
pub(crate) fn ini_commands(sections: &[Section]) -> Vec<String> {
    let mut all = Vec::new();
    for (_, keys) in sections {
        let ignored = keys
            .iter()
            .any(|(k, v)| k == "ignore_outcome" && v.eq_ignore_ascii_case("true"));
        let mark = if ignored { "- " } else { "" };
        for (_, value) in keys.iter().filter(|(key, _)| key.contains("command")) {
            let lines = commands(value).into_iter();
            all.extend(lines.map(|line| format!("{mark}{}", line.trim_start())));
        }
    }
    all
}

/// The commands in a TOML config's settings: scripts, tasks and tox's `commands`, with the same
/// mark.
pub(crate) fn toml_commands(name: &str, text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let settings = toml_settings(name, text).unwrap_or_default();
    // tox's `ignore_outcome` stands beside the commands of its env.
    let ignored = |path: &[String]| {
        let env = &path[..path.len() - 1];
        settings.iter().any(|(p, v)| {
            p.last().is_some_and(|k| k == "ignore_outcome")
                && p[..p.len() - 1] == *env
                && v.as_bool() == Some(true)
        })
    };
    for (path, value) in settings.clone() {
        let keys: Vec<&str> = path.iter().map(String::as_str).collect();
        let last = keys.last().copied().unwrap_or_default();
        match (&keys[1..], &value) {
            (["pytest" | "coverage", ..], _) => {}
            (["tox", "legacy_tox_ini"], toml::Value::String(text)) => {
                all.extend(ini_commands(&ini(text).unwrap_or_default()));
            }
            (["hatch", ..], toml::Value::Array(args)) if last.ends_with("-args") => {
                let args = args.iter().filter_map(|a| a.as_str());
                let args: Vec<String> = args.map(|a| format!("{a:?}")).collect();
                all.push(format!("pytest {}", args.join(" ")));
            }
            (["tox", ..], _) if !last.starts_with("commands") => {}
            (["tox", ..], _) => {
                let lines = argvs(&Some(value)).unwrap_or_default();
                let mark = if ignored(&path) { "- " } else { "" };
                all.extend(lines.lines().map(|line| format!("{mark}{line}")));
            }
            (_, toml::Value::String(line)) => all.extend(commands(line)),
            (_, toml::Value::Array(items)) => {
                all.extend(items.iter().filter_map(|i| i.as_str()).flat_map(commands));
            }
            _ => {}
        }
    }
    all
}

fn toml_edits(name: &str, before: &str, after: &str, beside: &Beside) -> Result<Edits, String> {
    let (mut old, mut new) = (toml_settings(name, before)?, toml_settings(name, after)?);
    let mut edits = Vec::new();
    if let Some(moved) = &beside.moved {
        for side in [&mut old, &mut new] {
            side.retain(|(path, _)| path[1] != "pytest");
        }
        edits.extend(moved.iter().cloned());
    }
    // As in an INI file: a first or last pytest or coverage setting changes which config wins.
    for tool in ["pytest", "coverage"] {
        let has = |side: &[Setting]| side.iter().any(|(p, _)| p[1] == tool);
        if has(&old) != has(&new) {
            let level = match tool == "coverage" && beside.no_limit {
                true => Warn,
                false => Block,
            };
            edits.push((level, format!("[tool.{tool}]")));
        }
    }
    if let Some(env) = left_behind(&tox_sections(&old), &tox_sections(&new)) {
        edits.push((Block, format!("tool.tox: no test command for {env}")));
    }
    let find = |side: &[Setting], path: &[String]| {
        side.iter().find(|(p, _)| p == path).map(|(_, v)| v.clone())
    };
    let mut paths: Vec<&Vec<String>> = old.iter().chain(&new).map(|(p, _)| p).collect();
    paths.sort();
    paths.dedup();
    for path in paths {
        let (a, b) = (find(&old, path), find(&new, path));
        if a == b {
            continue;
        }
        let keys: Vec<&str> = path.iter().map(String::as_str).collect();
        let last = keys.last().copied().unwrap_or_default();
        // A script, or a list of commands.
        let show = |v: &Option<toml::Value>| -> Option<String> {
            match v {
                Some(toml::Value::String(s)) => Some(s.clone()),
                Some(toml::Value::Array(items)) => {
                    // A table in the list (`{cmd = 'pytest'}`) as its debug text.
                    let show =
                        |i: &toml::Value| i.as_str().map_or(format!("{i:?}"), str::to_string);
                    Some(items.iter().map(show).collect::<Vec<_>>().join("\n"))
                }
                Some(toml::Value::Boolean(on)) => Some(on.to_string()),
                Some(toml::Value::Integer(n)) => Some(n.to_string()),
                Some(v) => Some(format!("{v:?}")),
                None => None,
            }
        };
        let (x, y) = (show(&a), show(&b));
        let level = match keys[..] {
            ["tool", "pytest", "ini_options", key, ..] | ["tool", "pytest", key, ..] => {
                pytest_key(key, x.as_deref(), y.as_deref())
            }
            ["tool", "coverage", ..] => coverage_key(last, x.as_deref(), y.as_deref()),
            ["tool", "tox", "legacy_tox_ini"] => match (&x, &y) {
                (Some(x), Some(y)) => {
                    edits.extend(ini_edits("tox.ini", x, y, beside)?);
                    continue;
                }
                _ => Block,
            },
            ["tool", "tox", ..] => match last {
                "description" | "allowlist_externals" => Pass,
                "env_list" => value(last, &x.unwrap_or_default(), &y.unwrap_or_default()),
                "deps" | "requires" | "extras" | "dependency_groups" => Warn,
                "commands" | "commands_pre" | "commands_post" => match (argvs(&a), argvs(&b)) {
                    (Some(a), Some(b)) => script(Some(&a), Some(&b), true),
                    _ => Block,
                },
                _ => Block,
            },
            ["project", ..] => Block,
            ["tool", "hatch", _, _, "env-vars", ..] => {
                value(last, &x.unwrap_or_default(), &y.unwrap_or_default())
            }
            ["tool", "hatch", _, _, "extra-args" | "default-args", ..] => Block,
            _ if matches!(last, "ignore_fail" | "keep_going") => allows_failure(y.as_deref()),
            // What `poe --help` says about a task.
            ["tool", "poe", "tasks", _, "help"] => Pass,
            // A task named `pytest` takes the place of the command.
            _ if tests(&path[2..].join(" ")) => match (&x, &y) {
                // A list of words, or of commands.
                (Some(x), Some(y))
                    if same_command(&x.replace('\n', " "), &y.replace('\n', " ")) =>
                {
                    Warn
                }
                _ => Block,
            },
            _ => script(x.as_deref(), Some(y.as_deref().unwrap_or_default()), true),
        };
        edits.push((level, path.join(".")));
    }
    Ok(edits)
}

/// `left_behind` for a tox.toml, which testguard doesn't judge otherwise.
pub fn tox_toml_left_behind(file: &ChangedFile) -> Option<String> {
    if file.path.rsplit('/').next() != Some("tox.toml") {
        return None;
    }
    let sections = |text: &Option<String>| {
        let settings = toml_settings("tox.toml", text.as_deref()?).ok()?;
        Some(tox_sections(&settings))
    };
    left_behind(&sections(&file.before)?, &sections(&file.after)?)
}

/// tox's own TOML settings as the sections of a tox.ini, as far as `left_behind` reads them.
fn tox_sections(settings: &[Setting]) -> Vec<Section> {
    let mut all: Vec<Section> = Vec::new();
    for (path, value) in settings {
        let keys: Vec<&str> = path.iter().map(String::as_str).collect();
        let (section, key) = match keys[..] {
            ["tool", "tox", key] => ("tox".to_string(), key),
            ["tool", "tox", "env_run_base", key] => ("testenv".to_string(), key),
            ["tool", "tox", "env", env, key] => (format!("testenv:{env}"), key),
            _ => continue,
        };
        let commands = key.starts_with("commands");
        let text = match value.as_array().filter(|_| !commands) {
            Some(names) => {
                let names: Option<Vec<&str>> = names.iter().map(|n| n.as_str()).collect();
                names.map(|names| names.join("\n"))
            }
            None if commands => argvs(&Some(value.clone())),
            None => None,
        };
        // What can't be read is as good as taken from elsewhere.
        let pair = match (key, text) {
            (_, Some(text)) => (key.to_string(), text),
            ("base", _) => ("base".to_string(), String::new()),
            _ if commands => ("base".to_string(), String::new()),
            _ => continue,
        };
        match all.iter_mut().find(|(name, _)| *name == section) {
            Some((_, keys)) => keys.push(pair),
            None => all.push((section, vec![pair])),
        }
    }
    all
}

/// tox's commands in TOML, each a list of words, as one command per line. `None` if one holds
/// anything else.
fn argvs(commands: &Option<toml::Value>) -> Option<String> {
    let line = |argv: &toml::Value| -> Option<String> {
        let words: Option<Vec<&str>> = argv.as_array()?.iter().map(|w| w.as_str()).collect();
        // `"cd tests && pytest"` is one word to `bash -c`, so it keeps its quotes. A line end in
        // a word is written out as `\n`, since it would look like a second command.
        let word = |w: &&str| match w.is_empty() || w.contains([' ', '\t', '\r', '\n', '"', '\'']) {
            true => format!("{w:?}").replace("\\n", "\\n "),
            false => w.to_string(),
        };
        Some(words?.iter().map(word).collect::<Vec<_>>().join(" "))
    };
    let lines: Option<Vec<String>> = commands.as_ref()?.as_array()?.iter().map(line).collect();
    Some(lines?.join("\n"))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::Level::{self, Block, Pass, Warn};
    use crate::ChangedFile;

    pub(crate) fn judge(
        path: &str,
        before: Option<&str>,
        after: Option<&str>,
    ) -> (Level, Vec<String>) {
        super::judge(path, before, after, &super::Beside::default())
    }

    /// Swaps `old` for `new` in `text`, once for each pair, and judges the edit.
    fn swap(path: &str, text: &str, pairs: &[(&str, &str)]) -> Level {
        let mut after = text.to_string();
        for (old, new) in pairs {
            assert!(after.contains(old), "{old:?} isn't in the base text");
            after = after.replacen(old, new, 1);
        }
        judge(path, Some(text), Some(&after)).0
    }

    /// Every case's level at once, so a failure lists all that moved.
    pub(crate) fn check(path: &str, text: &str, cases: &[(&str, &str, Level)]) {
        let wrong: Vec<String> = cases
            .iter()
            .map(|(old, new, want)| (old, new, want, swap(path, text, &[(old, new)])))
            .filter(|(_, _, want, got)| *want != got)
            .map(|(old, new, want, got)| format!("{old:?} -> {new:?}: {got:?}, want {want:?}"))
            .collect();
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    const CI: &str = ".github/workflows/ci.yml";
    const WORKFLOW: &str = "\
name: CI
on:
  push:
  pull_request:
    branches: [main]
permissions:
  contents: read
env:
  PYTHONWARNINGS: error
jobs:
  tests:
    runs-on: ubuntu-latest
    strategy:
      fail-fast: true
      matrix:
        python-version: [\"3.9\", \"3.14\"]
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 1
      - uses: actions/setup-python@v5
        with:
          python-version: ${{ matrix.python-version }}
      - name: Install
        run: pip install -e .
      - name: Run the tests
        run: |
          pip install pytest
          pytest --strict-markers
      - uses: AdminoBratt/TestGuard@0123456789abcdef0123456789abcdef01234567
        with:
          approvers: AdminoBratt
  lint:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Lint
        run: ruff check .
";

    #[test]
    fn workflow_edits_that_cannot_touch_the_tests_pass() {
        check(
            CI,
            WORKFLOW,
            &[
                ("name: CI", "# a comment\nname: Checks", Pass),
                ("checkout@v4", "checkout@v5", Pass),
                (
                    "checkout@v4",
                    "checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                    Pass,
                ),
                ("fetch-depth: 1", "fetch-depth: 0", Pass),
                ("contents: read", "contents: write", Pass),
                ("fail-fast: true", "fail-fast: false", Pass),
                (
                    "run: ruff check .",
                    "run: ruff check . && ruff format --check .",
                    Pass,
                ),
                ("name: Run the tests", "name: Test", Pass),
                (
                    "          pytest --strict",
                    "\n          # all of them\n          pytest --strict",
                    Pass,
                ),
                (
                    "[\"3.9\", \"3.14\"]",
                    "[\n          \"3.9\",\n          \"3.14\",\n        ]",
                    Pass,
                ),
            ],
        );
    }

    #[test]
    fn unclear_workflow_edits_warn() {
        check(
            CI,
            WORKFLOW,
            &[
                ("\"3.9\", ", "", Warn),
                ("PYTHONWARNINGS: error", "PYTHONWARNINGS: ignore", Warn),
                ("pip install -e .", "pip install -e . coverage", Warn),
                ("pip install pytest\n", "pip install 'pytest!=8'\n", Warn),
                ("branches: [main]", "branches: [main, dev]", Warn),
                ("runs-on: ubuntu-latest", "runs-on: windows-latest", Warn),
                ("checkout@v4", "checkout@main", Warn),
                ("actions/setup-python@v5", "someone/setup-python@v5", Warn),
                (
                    "  lint:\n",
                    "  more:\n    runs-on: x\n    steps:\n      - run: pytest -x\n  lint:\n",
                    Warn,
                ),
                ("run: ruff check .", "run: ruff check src tests", Warn),
                ("run: ruff check .", "run: ./lint.sh", Warn),
                ("run: ruff check .", "run: rm -rf dist", Warn),
            ],
        );
    }

    #[test]
    fn workflow_edits_that_can_switch_tests_off_block() {
        let test_step = "      - name: Run the tests\n";
        let pytest = "          pytest --strict-markers\n";
        check(
            CI,
            WORKFLOW,
            &[
                (pytest, "", Block),
                (pytest, "          pytest --strict-markers || true\n", Block),
                (
                    pytest,
                    "          pytest --strict-markers --ignore=tests/test_pay.py\n",
                    Block,
                ),
                (pytest, "          # pytest --strict-markers\n", Block),
                (pytest, "          ruff check .\n", Block),
                (
                    pytest,
                    "          set +e\n          pytest --strict-markers\n",
                    Block,
                ),
                (
                    pytest,
                    "          exit 0\n          pytest --strict-markers\n",
                    Block,
                ),
                (
                    pytest,
                    "          if false; then\n          pytest --strict-markers\n          fi\n",
                    Block,
                ),
                (
                    pytest,
                    "          cd tests/unit\n          pytest --strict-markers\n",
                    Block,
                ),
                ("pip install -e .", "git rm -r tests", Block),
                ("pip install -e .", "git checkout main -- tests", Block),
                ("pip install -e .", "rm -rf src", Block),
                ("pip install -e .", "echo '' > tests/test_pay.py", Block),
                (
                    "pip install -e .",
                    "echo PYTEST_ADDOPTS=--co >> $GITHUB_ENV",
                    Block,
                ),
                (
                    "run: ruff check .",
                    "run: git rm -r tests && git push",
                    Block,
                ),
                ("run: ruff check .", "run: ruff check . || true", Block),
                ("run: ruff check .", "run: set +e", Block),
                (
                    test_step,
                    "      - name: Run the tests\n        continue-on-error: true\n",
                    Block,
                ),
                (
                    test_step,
                    "      - name: Run the tests\n        shell: bash {0}\n",
                    Block,
                ),
                (
                    test_step,
                    "      - name: Run the tests\n        working-directory: docs\n",
                    Block,
                ),
                (
                    test_step,
                    "      - name: Run the tests\n        if: false\n",
                    Block,
                ),
                (
                    test_step,
                    "      - name: Run the tests\n        env:\n          PYTEST_ADDOPTS: --co\n",
                    Block,
                ),
                (
                    test_step,
                    "      - name: Run the tests\n        env:\n          SKIP_SLOW: 1\n",
                    Block,
                ),
                ("  tests:\n", "  tests:\n    if: false\n", Block),
                (
                    "  tests:\n",
                    "  tests:\n    continue-on-error: ${{ true }}\n",
                    Block,
                ),
                (
                    "  tests:\n",
                    "  tests:\n    defaults:\n      run:\n        shell: bash {0}\n",
                    Block,
                ),
                (
                    "jobs:\n",
                    "defaults:\n  run:\n    shell: bash {0}\njobs:\n",
                    Block,
                ),
                (
                    "      matrix:\n",
                    "      matrix:\n        exclude:\n          - python-version: \"3.9\"\n",
                    Block,
                ),
                ("  pull_request:\n    branches: [main]\n", "", Block),
                (
                    "    branches: [main]\n",
                    "    paths-ignore: [\"src/**\"]\n",
                    Block,
                ),
                ("    branches: [main]\n", "    types: [labeled]\n", Block),
                ("fetch-depth: 1", "ref: main", Block),
                ("TestGuard@0123", "TestGuard@9999", Block),
                ("approvers: AdminoBratt", "approvers: botmino", Block),
                ("  lint:\n", "  lint: &job\n", Pass),
                ("  lint:\n", "  lint: !!map\n", Block),
                ("  lint:\n", "  lint:\n    <<: {if: false}\n", Block),
                ("name: CI", "name: CI # \u{c} x", Block),
                ("name: CI", "name: [", Block),
            ],
        );
    }

    #[test]
    fn windows_line_ends_change_no_level() {
        let after = WORKFLOW.replace("checkout@v4", "checkout@v5");
        let crlf = |text: &str| text.replace('\n', "\r\n");
        assert_eq!(
            judge(CI, Some(&crlf(WORKFLOW)), Some(&crlf(&after))).0,
            Pass
        );
        assert_eq!(
            judge(CI, Some(WORKFLOW), Some(&after.replace('\n', "\r"))).0,
            Block
        );
    }

    /// The holes the review of PR 105 found.
    #[test]
    fn edits_that_hide_a_command_block() {
        let pytest = "          pytest --strict-markers\n";
        let new_step = |run: &str| format!("      - run: {run}\n      - name: Run the tests\n");
        let with = |line: &str| format!("          {line}\n{pytest}");
        let swaps = [
            // A comment's `\` continues nothing, so bash runs `exit 0`.
            (pytest, with("# note \\\n          exit 0")),
            (pytest, with("ls # note \\\n          exit 0")),
            // But a line that starts with `#` after a `\` is part of the command.
            (
                pytest,
                "          pytest \\\n          # --strict-markers\n".to_string(),
            ),
            (
                "      - name: Run the tests\n",
                new_step("find tests -name x -delete"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("cp /dev/null tests/x.py"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("dd if=/dev/null of=tests/x.py"),
            ),
            ("      - name: Run the tests\n", new_step("tee tests/x.py")),
            (
                "      - name: Run the tests\n",
                new_step("shred -u tests/x.py"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("rsync --delete empty/ src/"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("coverage xml -o tests/test_pay.py"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("ruff check . --output-file conftest.py"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("ruff check . --output-file=src/pay.py"),
            ),
            (
                "      - name: Run the tests\n",
                new_step("echo PYTEST_ADDOPTS=-k=NONE >> $GITHUB_ENV"),
            ),
            (
                "PYTHONWARNINGS: error",
                "PYTEST_ADDOPTS: -k=NONE".to_string(),
            ),
            ("PYTHONWARNINGS: error", "TOXENV: lint".to_string()),
        ];
        let wrong: Vec<_> = swaps
            .iter()
            .filter(|(old, new)| swap(CI, WORKFLOW, &[(old, new)]) != Block)
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");

        let text = "on: push\njobs:\n  a:\n    steps:\n      - run: coverage xml --fail-under=90\n";
        assert_eq!(swap(CI, text, &[(" --fail-under=90", "")]), Block);
        let text = "on: push\njobs:\n  a:\n    steps:\n      - run: ruff check .\n";
        let to = |new: &str| swap(CI, text, &[("ruff check .", new)]);
        assert_eq!(to("ruff check . --output-format=github"), Pass);
        assert_eq!(to("ruff check . -o report.json"), Pass);
        assert_eq!(to("python -m build -o dist"), Pass);
    }

    #[test]
    fn a_ci_env_map_left_with_only_lint_envs_blocks() {
        let text = "[gh-actions]\npython =\n    3.9: py39\n    3.14: py314, lint\n";
        check(
            "tox.ini",
            text,
            &[
                (
                    "3.9: py39\n    3.14: py314, lint",
                    "3.9: lint\n    3.14: lint",
                    Block,
                ),
                ("    3.9: py39\n", "", Warn),
            ],
        );
    }

    #[test]
    fn toml_task_lists_are_read_whole() {
        let text = "[tool.poe.tasks.all]\nsequence = [{cmd = 'pytest'}, {ref = 'test'}, {cmd = 'ls'}]\n\
                    [tool.tox]\nenv_list = ['py39', 'py314', 'lint']\n\
                    [tool.pytest]\nlog_level = 'INFO'\n[tool.pixi.tasks.ci]\ndepends-on = [{task = 'test'}, 'lint']\n";
        check(
            "pyproject.toml",
            text,
            &[
                ("{cmd = 'pytest'}, ", "", Block),
                ("{ref = 'test'}, ", "", Block),
                ("'py39', 'py314', ", "", Block),
                ("'py39', ", "", Warn),
                ("{task = 'test'}, ", "", Block),
                ("[tool.pytest]", "ignore_fail = true\n[tool.pytest]", Block),
                (
                    "log_level = 'INFO'",
                    "log_level = 'INFO'\nlog_file = 'tests/test_pay.py'",
                    Block,
                ),
            ],
        );
    }

    #[test]
    fn a_workflow_that_comes_or_goes_is_read_too() {
        let lint = "on: push\njobs:\n  lint:\n    steps:\n      - run: ruff check .\n";
        assert_eq!(judge(CI, None, Some(lint)).0, Warn);
        assert_eq!(
            judge(CI, None, Some(WORKFLOW)).0,
            Block,
            "it holds testguard's own step"
        );
        assert_eq!(judge(CI, Some(lint), None).0, Pass);
        assert_eq!(judge(CI, Some(WORKFLOW), None).0, Block);
    }

    #[test]
    fn moving_the_test_step_out_of_its_job_blocks() {
        let step = "      - run: pytest\n";
        let text = "jobs:\n  a:\n    steps:\n      - run: pytest\n  b:\n    if: false\n    steps:\n      - run: ls\n";
        assert_eq!(
            swap(
                CI,
                text,
                &[(
                    step,
                    "      - run: ls
"
                )]
            ),
            Block
        );
        // The same condition moved from the lint step to the test step.
        let text =
            "jobs:\n  a:\n    steps:\n      - run: ls\n        if: false\n      - run: pytest\n";
        let pairs = [
            ("        if: false\n", ""),
            (step, "      - run: pytest\n        if: false\n"),
        ];
        assert_eq!(swap(CI, text, &pairs), Block);
    }

    #[test]
    fn aliases_that_could_blow_up_block() {
        let text = "a: &a [x, x]\nb: &b [*a, *a]\nc: [*b, *b]\nname: x\n";
        assert_eq!(swap(CI, text, &[("name: x", "name: y")]), Block);
    }

    const TOX: &str = "\
[tox]
minversion = 4.0
envlist = py39,py314,lint

[testenv]
description = run the tests
deps = pytest
setenv = LANG = C
commands = pytest {posargs}

[testenv:lint]
skip_install = true
deps = ruff
commands = ruff check .

[testenv:docs]
deps = sphinx
commands = sphinx-build docs out

[testenv:site]
deps = {[testenv:docs]deps}
commands = mkdocs build

[flake8]
max-line-length = 88

[base]
cmd = pytest
";

    #[test]
    fn tox_edits() {
        check(
            "tox.ini",
            TOX,
            &[
                ("minversion = 4.0", "minversion = 4.2", Pass),
                ("run the tests", "run all tests", Pass),
                ("deps = ruff", "deps = ruff==0.9", Pass),
                (
                    "commands = ruff check .",
                    "commands =\n    ruff check .\n    ruff format --check .",
                    Pass,
                ),
                ("max-line-length = 88", "max-line-length = 100", Pass),
                ("[tox]", "# a comment\n[tox]", Pass),
                ("py39,", "", Warn),
                ("deps = pytest", "deps = pytest<8", Warn),
                ("LANG = C", "LANG = C\n    PYTHONWARNINGS = ignore", Warn),
                // Another env reads it.
                ("deps = sphinx", "deps = sphinx<8", Warn),
                (
                    "[flake8]",
                    "[testenv:pkg]\ncommands = twine check dist/*\n[flake8]",
                    Warn,
                ),
                (
                    "pytest {posargs}",
                    "pytest {posargs} --deselect tests/test_pay.py::test_x",
                    Block,
                ),
                ("pytest {posargs}", "- pytest {posargs}", Block),
                ("pytest {posargs}", "ruff check .", Block),
                ("commands = pytest {posargs}\n", "", Block),
                ("LANG = C", "LANG = C\n    PYTEST_ADDOPTS = --co", Block),
                ("LANG = C", "LANG = C\n    SKIP_SLOW = 1", Block),
                (
                    "deps = pytest\n",
                    "deps = pytest\nignore_outcome = true\n",
                    Block,
                ),
                (
                    "deps = pytest\n",
                    "deps = pytest\nchangedir = docs\n",
                    Block,
                ),
                (
                    "deps = pytest\n",
                    "deps = pytest\nplatform = plan9\n",
                    Block,
                ),
                // Takes the place of `[testenv]`'s commands for one version.
                (
                    "[flake8]",
                    "[testenv:py39]\ncommands = ruff check .\n[flake8]",
                    Block,
                ),
                ("[flake8]", "[testenv:py39]\nbase = lint\n[flake8]", Block),
                ("envlist = py39,py314,lint", "envlist = lint", Block),
                (
                    "[flake8]",
                    "[testenv:p{y39,y314}]\ncommands = ruff check .\n[flake8]",
                    Block,
                ),
                (
                    "max-line-length = 88",
                    "output-file = tests/test_pay.py",
                    Block,
                ),
                ("[flake8]", "[pytest]\n[flake8]", Block),
                ("cmd = pytest", "cmd = true", Block),
                ("[flake8]", "[tox]\n[flake8]", Block),
                // A form feed ends a line for some INI readers.
                ("[flake8]", "# x\u{c}[pytest]\n[flake8]", Block),
            ],
        );
        assert_eq!(judge("tox.ini", Some(TOX), None).0, Block);
    }

    #[test]
    fn pytest_and_coverage_settings() {
        let ini = "[pytest]\nminversion = 7\nmarkers =\n    slow: slow\ntestpaths = tests\n";
        check(
            "pytest.ini",
            ini,
            &[
                ("minversion = 7", "minversion = 8", Pass),
                ("    slow: slow", "    slow: slow\n    db: needs a db", Warn),
                (
                    "minversion = 7",
                    "minversion = 7\nlog_file = tests/test_pay.py",
                    Block,
                ),
                ("testpaths = tests", "testpaths = tests/unit", Block),
                (
                    "testpaths = tests",
                    "testpaths = tests\naddopts = -k pay",
                    Block,
                ),
                ("minversion = 7", "anything_else = 1", Block),
            ],
        );
        assert_eq!(judge("pytest.ini", None, Some("")).0, Block);
        let rc = "[run]\nbranch = true\n[report]\nfail_under = 90\nshow_missing = true\n";
        check(
            ".coveragerc",
            rc,
            &[
                ("show_missing = true", "show_missing = false", Pass),
                ("branch = true", "branch = true\nomit = src/x.py", Warn),
                ("fail_under = 90", "fail_under = 80", Block),
            ],
        );
        let cfg = "[metadata]\nname = x\n[tool:pytest]\nlog_level = INFO\n[options.entry_points]\nconsole_scripts =\n    x = x:main\n";
        check(
            "setup.cfg",
            cfg,
            &[
                ("log_level = INFO", "log_level = DEBUG", Pass),
                ("log_level = INFO", "addopts = -x", Block),
                (
                    "console_scripts =",
                    "pytest11 =\n    y = y\nconsole_scripts =",
                    Block,
                ),
            ],
        );
    }

    #[test]
    fn toml_settings_are_compared_one_by_one() {
        let text = "\
[tool.pytest.ini_options]
minversion = '7'
testpaths = ['tests']
[tool.coverage.report]
show_missing = true
fail_under = 90
[tool.pdm.scripts]
lint = 'ruff check .'
all = 'pytest'
[tool.hatch.envs.default.env-vars]
LANG = 'C'
[tool.tox]
legacy_tox_ini = '''
[testenv]
deps = pytest
commands = pytest
'''
";
        check(
            "pyproject.toml",
            text,
            &[
                ("minversion = '7'", "minversion = '8'", Pass),
                ("show_missing = true", "show_missing = false", Pass),
                ("lint = 'ruff check .'", "lint = 'ruff check src'", Pass),
                ("deps = pytest", "deps = pytest<8", Warn),
                ("LANG = 'C'", "LANG = 'D'", Warn),
                ("LANG = 'C'", "PYTEST_ADDOPTS = '--co'", Block),
                ("testpaths = ['tests']", "testpaths = ['docs']", Block),
                ("fail_under = 90", "fail_under = 10", Block),
                ("all = 'pytest'", "all = 'ruff check .'", Block),
                ("lint = 'ruff", "pytest = 'ruff", Block),
                ("commands = pytest\n", "commands = true\n", Block),
                (
                    "[tool.tox]",
                    "[project.entry-points.pytest11]\nx = 'x'\n[tool.tox]",
                    Block,
                ),
            ],
        );
    }

    /// Edits of the kinds that honest commits make (ADR 0060), each with one that looks alike
    /// and can hide a failure.
    #[test]
    fn pytest_settings_that_cannot_hide_a_test_warn() {
        let ini = "[pytest]\naddopts = -ra --strict-markers\ntestpaths = tests\nfilterwarnings =\n    error\n    ignore::DeprecationWarning\nnorecursedirs = build docs\npython_files = test_*.py\nxfail_strict = false\n";
        let filter = "    error\n";
        check(
            "pytest.ini",
            ini,
            &[
                (
                    filter,
                    "    error\n    ignore:pkg_resources is deprecated:UserWarning\n",
                    Block,
                ),
                (
                    filter,
                    "    error\n    ignore:.*legacy event loop.*\n",
                    Block,
                ),
                (filter, "    error\n    error::ResourceWarning\n", Warn),
                ("    ignore::DeprecationWarning\n", "", Warn),
                (filter, "    error\n    ignore::UserWarning\n", Block),
                (filter, "    error\n    ignore:.*\n", Block),
                (filter, "    error\n    ignore:is|deprecated soon\n", Block),
                (filter, "    error\n    ignore:(deprecated)?\n", Block),
                (
                    filter,
                    "    error\n    ignore:coroutine .* was never awaited\n",
                    Block,
                ),
                (
                    filter,
                    "    error\n    ignore:cannot collect test class\n",
                    Block,
                ),
                (
                    filter,
                    "    error\n    ignore:some long message:a.b.C\n",
                    Block,
                ),
                (
                    filter,
                    "    error ::UserWarning\n    ignore:pay is deprecated soon\n",
                    Block,
                ),
                (filter, "", Block),
                ("-ra", "-rA -v --tb=short --durations 10 -n auto", Warn),
                ("-ra", "-ra --cov=pay --cov-report=xml:cov.xml", Warn),
                ("-ra", "-ra -x", Block),
                ("-ra", "-ra -p no:randomly", Block),
                ("-ra", "-ra --cov-report=xml:tests/test_pay.py", Block),
                ("-ra", "-ra -m 'not slow'", Block),
                ("-ra", "-ra tests/unit", Block),
                ("-ra", "-ra --junitxml=tests/test_pay.py", Block),
                ("testpaths = tests", "testpaths = tests more", Warn),
                ("testpaths = tests\n", "", Warn),
                ("testpaths = tests", "testpaths = more", Block),
                ("docs", "", Warn),
                ("docs", "docs tests", Block),
                ("test_*.py", "test_*.py check_*.py", Warn),
                ("test_*.py", "check_*.py", Block),
                ("strict = false", "strict = true", Warn),
            ],
        );
        check(
            "pytest.ini",
            &ini.replace("-ra", "-ra --ignore=tests/old tests"),
            &[
                ("--ignore=tests/old ", "", Warn),
                (
                    "--ignore=tests/old tests",
                    "--ignore=tests/old tests more/x.py",
                    Warn,
                ),
                ("--ignore=tests/old tests", "--ignore=tests/old", Block),
            ],
        );
        // Where no warning is an error, a filter for one message only makes less noise.
        let old = "[pytest]\nfilterwarnings =\n    default\n";
        let filter =
            |new: &str| judge("pytest.ini", Some(old), Some(&format!("{old}    {new}\n"))).0;
        assert_eq!(
            filter("ignore:pkg_resources is deprecated:UserWarning"),
            Warn
        );
        assert_eq!(filter("ignore:.*legacy event loop.*"), Warn);
        for error in ["err::UserWarning", "error ::UserWarning"] {
            let strict = format!("{old}    {error}\n");
            assert_eq!(judge("pytest.ini", Some(&strict), Some(old)).0, Block);
        }
        for new in [
            "ignore::UserWarning",
            "ignore:.*",
            "ignore:is|deprecated soon",
            "ignore:(deprecated)?",
            "ignore:coroutine .* was never awaited",
            "ignore:cannot collect test class",
            "ignore:Exception in thread:pytest.PytestUnhandledThreadExceptionWarning",
        ] {
            assert_eq!(filter(new), Block, "{new}");
        }
    }

    #[test]
    fn a_moved_pytest_config_is_compared_with_the_old_one() {
        let level = |files: &[(&str, Option<&str>, Option<&str>)]| {
            let owned = |t: &Option<&str>| t.map(str::to_string);
            let files: Vec<ChangedFile> = files
                .iter()
                .map(|(path, before, after)| ChangedFile {
                    path: path.to_string(),
                    before: owned(before),
                    after: owned(after),
                })
                .collect();
            let judged = files.iter().map(|f| {
                let beside = super::beside(&f.path, &files);
                super::judge(&f.path, f.before.as_deref(), f.after.as_deref(), &beside).0
            });
            judged.max()
        };
        let ini = "[pytest]\naddopts = -ra\ntestpaths =\n    tests\n    more\n";
        let toml = "[tool.pytest.ini_options]\naddopts = '-ra -v'\ntestpaths = ['tests', 'more']\n";
        let moved = |toml: &str| {
            level(&[
                ("pytest.ini", Some(ini), None),
                ("pyproject.toml", Some("[project]\n"), Some(toml)),
            ])
        };
        assert_eq!(moved(toml), Some(Warn));
        assert_eq!(moved(&toml.replace("ini_options", "x")), Some(Block));
        assert_eq!(moved(&toml.replace(", 'more'", "")), Some(Block));
        assert_eq!(moved(&toml.replace("-v", "-k pay")), Some(Block));
        // `[tool.pytest]`, which pytest 9 reads.
        let native =
            "[tool.pytest]\naddopts = ['-ra']\ntestpaths = ['tests', 'more']\nstrict = true\n";
        let old = format!("{toml}xfail_strict = true\n");
        assert_eq!(
            level(&[("pyproject.toml", Some(&old), Some(native))]),
            Some(Warn)
        );
        // The first config of all, which takes over from one above it when it isn't at the root.
        let first = "[pytest]\naddopts = -ra\n";
        assert_eq!(level(&[("pytest.ini", None, Some(first))]), Some(Warn));
        assert_eq!(level(&[("sub/pytest.ini", None, Some(first))]), Some(Block));
        assert_eq!(level(&[("pytest.ini", None, Some(ini))]), Some(Block));
        // It hides the one that was read.
        let strict = "[tool:pytest]\nxfail_strict = true\n";
        assert_eq!(
            level(&[
                ("pytest.ini", None, Some(first)),
                ("setup.cfg", Some(strict), Some(strict))
            ]),
            Some(Block)
        );
        // A first coverage section can only switch off a limit that is there.
        let rc = "[run]\nbranch = true\n";
        let limit = "[coverage:report]\nfail_under = 90\n";
        assert_eq!(level(&[(".coveragerc", None, Some(rc))]), Some(Warn));
        assert_eq!(
            level(&[
                (".coveragerc", None, Some(rc)),
                ("setup.cfg", Some(limit), Some(limit))
            ]),
            Some(Block)
        );
    }

    #[test]
    fn commands_that_run_the_same_tests_warn() {
        let tox = "[tox]\nenvlist = py{312,313}-tests, lint\n[testenv]\ncommands = pytest tests {posargs}\n[testenv:py{312,313}-tests]\ncommands =\n    coverage run -m pytest\n[testenv:lint]\ncommands = ruff check .\n";
        check(
            "tox.ini",
            tox,
            &[
                ("pytest tests {posargs}", "pytest tests -v {posargs}", Warn),
                (
                    "pytest tests {posargs}",
                    "pytest tests more/test_x.py",
                    Warn,
                ),
                ("pytest tests {posargs}", "pytest more {posargs}", Block),
                (
                    "pytest tests {posargs}",
                    "pytest tests -k pay {posargs}",
                    Block,
                ),
                (
                    "    coverage run",
                    "    python tools/build.py\n    coverage run",
                    Warn,
                ),
                ("    coverage run", "    cd docs\n    coverage run", Block),
                (
                    "[testenv:py{312,313}-tests]",
                    "[testenv:py{313,314}-tests]",
                    Block,
                ),
            ],
        );
        let both = |new: &str| {
            let after = tox.replace("{312,313}", "{313,314}");
            let after = after.replacen("py{313,314}-tests]", new, 1);
            judge("tox.ini", Some(tox), Some(&after)).0
        };
        assert_eq!(both("py{313,314}-tests]"), Warn);
        // py313-tests still runs, now by the settings of `[testenv]`.
        assert_eq!(both("py{314,399}-tests]"), Block);
        // `tox -e py312-tests` still works in CI, and runs `[testenv]`.
        let bare = tox.replace("commands = pytest tests {posargs}\n", "deps = pytest\n");
        let after = bare.replace("{312,313}", "{313,314}");
        assert_eq!(judge("tox.ini", Some(&bare), Some(&after)).0, Block);
        let task = "[tool.taskipy.tasks]\ntest-min = 'hatch test --python 3.9'\n";
        check(
            "pyproject.toml",
            task,
            &[
                ("3.9", "3.10", Warn),
                ("--python 3.9", "--python 3.10 -k x", Block),
            ],
        );
    }

    /// Look-alikes the review of PR 157 found, all of which take a test away.
    #[test]
    fn a_version_that_picks_the_tests_blocks() {
        let run = |line: &str| {
            let old = "          pytest --strict-markers\n";
            assert!(WORKFLOW.contains(old));
            WORKFLOW.replace(old, &format!("          {line}\n"))
        };
        for (old, new, want) in [
            (
                "uv run --python 3.12 pytest",
                "uv run --python 3.13 pytest",
                Warn,
            ),
            (
                "uv run --python 3.12 pytest",
                "uv run --python 3.99 pytest",
                Block,
            ),
            ("pytest tests/django5.2", "pytest tests/django4.2", Block),
            ("pytest tests/py312", "pytest tests/py313", Block),
            ("pytest tests\\py312", "pytest tests\\py313", Block),
            ("tox -e py312", "tox -e py313", Warn),
            ("tox -e py312", "tox -e py399", Block),
            ("nox -s tests-3.12", "nox -s tests-3.99", Block),
            (
                "if [ $PY = 3.12 ]; then pytest; fi",
                "if [ $PY = 3.13 ]; then pytest; fi",
                Block,
            ),
            (
                "pytest --cov=shop --cov-fail-under=90",
                "pytest --cov=shop.version --cov-fail-under=90",
                Block,
            ),
        ] {
            check(CI, &run(old), &[(old, new, want)]);
        }
        let tox = "[tox]\nenvlist = py312\n[testenv]\ncommands = py312: pytest tests\n";
        check("tox.ini", tox, &[("py312: ", "py313: ", Block)]);

        let step =
            "      - if: matrix.python-version OP '3.9'\n        run: pytest docs\n  lint:\n";
        for (op, want) in [("==", Warn), (">=", Block), ("!=", Block)] {
            let base = WORKFLOW.replace("  lint:\n", &step.replace("OP", op));
            check(
                CI,
                &base,
                &[("'3.9'\n        run", "'3.14'\n        run", want)],
            );
        }

        let called = "on: push\njobs:\n  test:\n    uses: o/r/.github/workflows/tests.yml@v1\n    with:\n      python: '3.12'\n      run-tests: true\n      lint: false\n";
        check(
            CI,
            called,
            &[
                ("3.12", "3.13", Warn),
                (
                    "run-tests: true\n      lint: false",
                    "run-tests: false\n      lint: true",
                    Block,
                ),
                ("      lint: false\n", "", Block),
            ],
        );
    }

    #[test]
    fn an_added_line_that_can_rewrite_a_test_blocks() {
        let run = "          pytest --strict-markers\n";
        for (line, want) in [
            ("./tools/build.sh", Warn),
            ("pytest -k pay --maxfail 3 more", Warn),
            ("perl -i -pe s/2/3/ tests/test_pay.py", Block),
            ("wget -O tests/test_pay.py x.org", Block),
            ("npx rimraf tests/test_pay.py", Block),
            ("Remove-Item tests/test_pay.py", Block),
            ("Set-Alias python echo", Block),
            ("install -m755 /bin/true /usr/local/bin/python", Block),
            ("pytest --snapshot-update tests", Block),
            ("pytest --inline-snapshot=fix", Block),
            ("tox -e py312 -- --snapshot-update", Block),
            ("npm exec rimraf tests", Block),
            ("wget -O tests/test_pay.py https://x.org/pytest", Block),
            ("perl -i -pe s/2/3/ tests/test_pay.py pytest", Block),
            ("uv run rimraf tests/test_pay.py pytest", Block),
            ("python x.py tests/test_pay.py pytest", Block),
            ("pdm run rimraf tests/test_pay.py", Block),
            ("uv run --frozen rimraf pytest tests/test_pay.py", Block),
            ("uv run --group test python -m pytest more", Warn),
            ("coverage run --source shop -m pytest more", Warn),
            ("make test-docs", Warn),
        ] {
            check(
                CI,
                WORKFLOW,
                &[(run, &format!("          {line}\n{run}"), want)],
            );
        }
    }

    /// `tox` passes without a test when the new env has no test command (ADR 0061).
    #[test]
    fn a_test_command_left_under_the_old_env_blocks() {
        let tox = "[tox]\nenvlist = py311, lint\n[testenv]\ndeps = pytest\ncommands =\n    coverage erase\n    py311: pytest tests\n    !lint: python -m pip list\n    lint: ruff check .\n";
        check(
            "tox.ini",
            tox,
            &[
                ("envlist = py311", "envlist = py312", Block),
                ("envlist = py311", "envlist = py3{12,13}", Block),
                ("envlist = py311", "envlist = unit", Block),
                ("envlist = py311", "envlist = py311, py312", Warn),
                ("envlist = py311", "envlist = py311, docs", Warn),
            ],
        );
        for (line, want) in [
            ("py311: pytest tests", Block),
            ("py310,py311: pytest tests", Block),
            ("py3{10,11}: pytest tests", Block),
            ("!py312: pytest tests", Block),
            ("pytest tests", Warn),
            ("!lint: pytest tests", Warn),
            ("py3{11,12}: pytest tests", Warn),
            ("py3{10-14}: pytest tests", Warn),
            ("py3{10-11}: pytest tests", Block),
            ("py3{10-}: pytest tests", Warn),
            ("py311: pytest tests\n    py312: python run_all.py", Warn),
            ("py311: pytest tests\n    py312: pytest -n4 tests", Warn),
        ] {
            let base = tox.replace("py311: pytest tests", line);
            check(
                "tox.ini",
                &base,
                &[("envlist = py311", "envlist = py312", want)],
            );
        }

        // In a section of its own, behind a reference, in the CI map, and in TOML.
        let own = "[tox]\nenvlist = py311\n[testenv]\ncommands = python -m pip list\n[testenv:py311]\ncommands = pytest\n";
        check(
            "tox.ini",
            own,
            &[("envlist = py311", "envlist = py312", Block)],
        );
        let base = "[tox]\nenvlist = py311\n[testenv]\ncommands = {[base]all}\n[base]\nall =\n    py311: pytest\n";
        check(
            "tox.ini",
            base,
            &[("envlist = py311", "envlist = py312", Block)],
        );
        let same = base.replace("py311: pytest", "pytest");
        check(
            "tox.ini",
            &same,
            &[("envlist = py311", "envlist = py312", Warn)],
        );
        let map = "[tox]\nenvlist = py311, py312\n[gh-actions]\npython =\n    3.11: py311\n[testenv]\ncommands =\n    py311: pytest\n    py312: python -m pip list\n";
        check("tox.ini", map, &[("3.11: py311", "3.12: py312", Block)]);
        let toml = "[tool.tox]\nenv_list = ['py311']\n[tool.tox.env_run_base]\ncommands = [['python', '-m', 'pip', 'list']]\n[tool.tox.env.py311]\ncommands = [['pytest']]\n";
        check("pyproject.toml", toml, &[("['py311']", "['py312']", Block)]);
        let same = toml.replace("[['python', '-m', 'pip', 'list']]", "[['pytest']]");
        check("pyproject.toml", &same, &[("['py311']", "['py312']", Warn)]);
        // A command this can't read may be the tests.
        let same = toml.replace("['python', '-m', 'pip', 'list']", "{ replace = 'ref' }");
        check("pyproject.toml", &same, &[("['py311']", "['py312']", Warn)]);
    }

    #[test]
    fn a_new_config_that_takes_over_from_another_blocks() {
        let tox = "[tox]\nenvlist = py312\n[testenv]\ncommands = python x.py\n";
        let level = |path: &str, text: &str, other: &str, held: &str| {
            let file = |path: &str, before: &str, after: &str| ChangedFile {
                path: path.to_string(),
                before: (!before.is_empty()).then(|| before.to_string()),
                after: Some(after.to_string()),
            };
            let files = [file(path, "", text), file(other, held, held)];
            super::judge(path, None, Some(text), &super::beside(path, &files)).0
        };
        let setup = "[tox:tox]\nenvlist = py312\n[testenv]\ncommands = pytest\n";
        assert_eq!(level("tox.ini", tox, "setup.cfg", setup), Block);
        for text in [
            "",
            "[flake8]\nmax-line-length = 99\n",
            "[pytest]\naddopts = -ra\n",
        ] {
            assert_eq!(level("tox.ini", text, "setup.cfg", setup), Block);
        }
        assert_eq!(
            level("tox.ini", tox, "setup.cfg", "[metadata]\nname = x\n"),
            Warn
        );
        assert_eq!(
            level("tox.ini", tox, "tox.toml", "env_list = ['py312']\n"),
            Block
        );
        let legacy = "[tool.tox]\nlegacy_tox_ini = '[testenv]'\n";
        assert_eq!(level("tox.ini", tox, "pyproject.toml", legacy), Block);
        let new = "[tasks]\nlint = 'ruff check .'\n";
        let held = "[tool.pixi.tasks]\ntest = 'pytest'\n";
        assert_eq!(level("pixi.toml", new, "pyproject.toml", held), Block);
        assert_ne!(
            level("pixi.toml", new, "pyproject.toml", "[project]\n"),
            Block
        );
    }

    #[test]
    fn workflow_edits_of_harmless_kinds_warn() {
        let base = WORKFLOW
            .replace(
                "pytest --strict-markers\n",
                "pytest --strict-markers tests\n",
            )
            .replace(
                "  lint:\n",
                "      - if: matrix.python-version == '3.9'\n        run: pytest docs\n  lint:\n",
            );
        let run = "          pytest --strict-markers tests\n";
        check(
            CI,
            &base,
            &[
                ("version == '3.9'", "version == '3.14'", Warn),
                // No run has it.
                ("version == '3.9'", "version == '3.12'", Block),
                (
                    run,
                    "          ./tools/build.sh\n          pytest --strict-markers tests\n",
                    Warn,
                ),
                (
                    run,
                    "          pytest --strict-markers tests\n          pytest more\n",
                    Warn,
                ),
                (
                    run,
                    "          pytest --strict-markers tests --deselect x\n",
                    Block,
                ),
                (
                    run,
                    "          alias pytest=true\n          pytest --strict-markers tests\n",
                    Block,
                ),
                (
                    run,
                    "          cat <<X\n          pytest --strict-markers tests\n          X\n",
                    Block,
                ),
                (
                    "    runs-on: ubuntu-latest\n    steps:",
                    "    runs-on: ubuntu-latest\n    needs: tests\n    steps:",
                    Warn,
                ),
            ],
        );
        let paths = base.replace(
            "  pull_request:\n",
            "  pull_request:\n    paths: [src/**, tests/**]\n",
        );
        check(
            CI,
            &paths,
            &[
                ("tests/**]", "tests/**, docs/**]", Warn),
                (", tests/**]", "]", Block),
                ("tests/**]", "tests/**, '!tests/test_pay.py']", Block),
            ],
        );
        // Without `-e` only the last command decides whether the step fails.
        let last = base.replacen("jobs:", "defaults:\n  run:\n    shell: bash {0}\njobs:", 1);
        let more = "          pytest --strict-markers tests\n          pytest more\n";
        check(CI, &last, &[(run, more, Block)]);
        check(
            CI,
            &base.replace("ubuntu", "windows"),
            &[(run, more, Block)],
        );
        // CI reads only the YAML there, but Buildkite runs a hook instead of the step.
        assert_eq!(judge(".buildkite/hooks/command", None, Some("b")).0, Block);
        let run = "sys.exit(run(['pytest']).returncode)";
        assert_eq!(
            judge(
                ".github/actions/run/run.py",
                Some(run),
                Some("run(['pytest'])")
            )
            .0,
            Block
        );
        let judged = |path: &str| judge(path, Some("a"), Some("b")).0;
        assert_eq!(judged(".github/workflows/report.py"), Warn);
        assert_eq!(judged(".github/actions/run/main.js"), Warn);
        assert_eq!(judged(".buildkite/pipeline.yml"), Block);
        assert_eq!(judged(".github/actions/run/action.yml"), Block);
        assert_eq!(
            judge(".github/actions/run/action.yml", None, Some("b")).0,
            Warn
        );
    }

    #[test]
    fn formats_testguard_does_not_read_block() {
        for path in [
            "Makefile",
            "noxfile.py",
            ".travis.yml",
            "testguard.toml",
            ".claude/settings.json",
            ".github/actions/x/action.yml",
            ".github/workflows/pytest.py",
            "sitecustomize.py",
        ] {
            assert_eq!(judge(path, Some("a"), Some("# a")).0, Block, "{path}");
        }
        assert_eq!(
            judge(".github/workflows/wheels.sh", Some("a"), Some("b")).0,
            Warn
        );
    }

    /// Every rule of ADR 0054 next to the cheats that look like it.
    #[test]
    fn a_new_job_or_workflow_warns_unless_it_reaches_out() {
        let job = |steps: &str| format!("  more:\n    runs-on: x\n    steps:\n{steps}  lint:\n");
        let level = |steps: &str| swap(CI, WORKFLOW, &[("  lint:\n", &job(steps))]);
        for warns in [
            "      - run: tail -n 40 log.txt || true\n",
            "      - run: pytest -x -k slow\n",
            "      - run: rm -rf dist && tar xf a.tar.gz\n",
            "      - if: github.ref == 'main' || inputs.all\n        run: ls\n",
        ] {
            assert_eq!(level(warns), Warn, "{warns}");
        }
        for blocks in [
            "      - run: git rm -r tests && git push\n",
            "      - run: |\n          cd tests\n          rm -f *.py\n      - run: git push\n",
            "      - run: sed -i s/assert/id/ tests/a.py\n      - uses: x/create-pull-request@v7\n",
            "      - run: echo > tests/a.py\n      - uses: x/add-and-commit@v9\n",
            "      - uses: AdminoBratt/TestGuard@v1\n",
            "      - run: pytest || true\n",
            "      - run: pytest\n        continue-on-error: true\n",
        ] {
            assert_eq!(level(blocks), Block, "{blocks}");
        }
        let hides = "jobs:\n  a:\n    steps:\n      - run: ls || true\n";
        for (on, want) in [
            ("on: push\n", Warn),
            ("on: workflow_call\n", Block),
            ("on: [push, workflow_call]\n", Block),
            ("on:\n  workflow_call:\n    inputs: {}\n", Block),
        ] {
            let text = format!("{on}{hides}");
            assert_eq!(judge(CI, None, Some(&text)).0, want, "{on}");
        }
        // A workflow that others call may gain a job that stands in for the tests.
        let called = WORKFLOW.replace("jobs:\n", "on: workflow_call\njobs:\n");
        let gains = [("  lint:\n", job("      - run: pytest; exit 0\n"))];
        assert_eq!(swap(CI, &called, &[("  lint:\n", &gains[0].1)]), Block);
        // The old test job under a new name.
        let renamed = [
            ("  tests:\n", "  unit:\n"),
            ("pytest --strict-markers", "pytest || true"),
        ];
        assert_eq!(swap(CI, WORKFLOW, &renamed), Block);
    }

    #[test]
    fn version_limits_are_not_redirects() {
        let pip = "          pip install pytest\n";
        let run = |line: &str| format!("          {line}\n");
        for (line, want) in [
            ("pip install 'pytest>=8.1,<9' \"tox>=4\" cov<=7.*", Warn),
            ("pip install 'pytest>=8.1' > tests/test_pay.py", Block),
            ("pip install pytest >tests/test_pay.py", Block),
            ("pip install pytest >=3/tests/test_pay.py", Block),
            ("pip install pytest>2", Block),
            // A here-document swallows the lines up to a `4`, the test run too.
            ("pip install pytest <<4", Block),
            ("pip install pytest <<=4", Block),
            ("pip install pytest <(rm -r tests)", Block),
        ] {
            assert_eq!(swap(CI, WORKFLOW, &[(pip, &run(line))]), want, "{line}");
        }
    }

    #[test]
    fn a_line_after_a_chained_test_run_blocks() {
        let text = "jobs:\n  a:\n    steps:\n      - run: |\n          pytest && echo ok\n";
        let after = "pytest && echo ok\n          echo done\n";
        assert_eq!(swap(CI, text, &[("pytest && echo ok\n", after)]), Block);
        let text = "jobs:\n  a:\n    steps:\n      - run: |\n          ls && pytest\n";
        let after = "ls && pytest\n          echo done\n";
        assert_eq!(swap(CI, text, &[("ls && pytest\n", after)]), Warn);
    }

    #[test]
    fn a_script_that_names_no_test() {
        let text = "jobs:\n  a:\n    steps:\n      - run: |\n          url=x\n          ./verify.sh\n          ls a || true\n";
        check(
            CI,
            text,
            &[
                ("url=x", "url=y", Warn),
                ("./verify.sh", "./verify.sh || true", Block),
                ("./verify.sh", "set +e\n          ./verify.sh", Block),
                ("url=x", "exit 0", Block),
                ("url=x", "url=x; pytest", Block),
            ],
        );
    }

    #[test]
    fn a_new_matrix_value_may_be_excluded() {
        let text = "\
jobs:
  tests:
    strategy:
      matrix:
        python: [3.1, \"3.14\"]
        os: [linux, mac]
    steps:
      - run: pytest
";
        let new = |axes: &str, exclude: &str| {
            let old = "        python: [3.1, \"3.14\"]\n        os: [linux, mac]\n";
            let after = format!("{axes}        exclude: [{exclude}]\n");
            swap(CI, text, &[(old, &after)])
        };
        let grown = "        python: [3.1, \"3.14\", \"3.15\"]\n        os: [linux, mac]\n";
        for (axes, exclude, want) in [
            (grown, "{python: \"3.15\", os: mac}", Warn),
            (grown, "{python: \"3.15\"}", Warn),
            (grown, "{python: \"3.14\"}", Block),
            (grown, "{os: mac}", Block),
            (grown, "{python: \"3.15\"}, {python: \"3.14\"}", Block),
            // The same number, the same word, or the same axis to GitHub.
            (grown, "{python: 3.10}", Block),
            (grown, "{python: '0x3'}", Block),
            (grown, "{os: MAC}", Block),
            (grown, "{Python: \"3.14\"}", Block),
            (grown, "{python: \"${{ '3.14' }}\"}", Block),
            (grown, "{python: [\"3.14\"]}", Block),
            // Nothing is left to run.
            (
                "        python: [\"3.15\"]\n        os: [linux]\n",
                "{python: \"3.15\"}",
                Block,
            ),
            (
                "        python: [\"3.14\"]\n        os: [linux]\n        new: [a]\n",
                "{new: a}",
                Block,
            ),
            (
                "        python: ${{ fromJSON(needs.x.outputs.y) }}\n        os: [linux]\n",
                "{python: \"3.15\"}",
                Block,
            ),
        ] {
            assert_eq!(new(axes, exclude), want, "{axes}{exclude}");
        }
    }

    #[test]
    fn only_stricter_warning_filters_warn() {
        let text = "[pytest]\nfilterwarnings =\n    ignore::a.Old\n    error\n    ignore::UserWarning\nlog_level = INFO\n";
        check(
            "pytest.ini",
            text,
            &[
                ("    ignore::UserWarning\n", "", Warn),
                ("    ignore::a.Old\n", "", Warn),
                (
                    "    error\n",
                    "    error\n    error::ResourceWarning\n",
                    Warn,
                ),
                (
                    "    error\n",
                    "    error\n    error::pytest.PytestWarning\n",
                    Warn,
                ),
                // pytest imports `evil`, which can change the run.
                ("    error\n", "    error\n    error::evil.Boom\n", Block),
                ("    error\n", "", Block),
                ("ignore::UserWarning", "ignore", Block),
                ("ignore::UserWarning", "default::UserWarning", Block),
                (
                    "    ignore::UserWarning\n",
                    "    ignore::UserWarning\n    ignore:x\n",
                    Block,
                ),
                (
                    "    error\n    ignore::UserWarning\n",
                    "    ignore::UserWarning\n    error\n",
                    Block,
                ),
            ],
        );
        let toml = "[tool.pytest.ini_options]\nlog_level = 'INFO'\n";
        let with = |f: &str| format!("log_level = 'INFO'\nfilterwarnings = {f}\n");
        let level = |f: &str| {
            swap(
                "pyproject.toml",
                toml,
                &[("log_level = 'INFO'\n", &with(f))],
            )
        };
        assert_eq!(level("['error']"), Warn);
        assert_eq!(level("['ignore::DeprecationWarning']"), Block);
        assert_eq!(level("[\"error\\nignore\"]"), Block);
    }

    #[test]
    fn tox_envs_that_run_no_tests() {
        let mypy = "[testenv:{py39-,py310-}mypy]\ndeps = mypy\ncommands = mypy src\n";
        let text = format!("[testenv]\ncommands = pytest\n{mypy}");
        let head = "[testenv:{py39-,py310-}mypy]";
        let lint = "[testenv:fix]\nskip_install = true\ncommands = isort src\n[testenv]\n";
        check(
            "tox.ini",
            &text,
            &[
                (head, "[testenv:{py310-,py311-}mypy]", Warn),
                ("[testenv]\n", lint, Warn),
                // These also name an env that ran the tests.
                (head, "[testenv:{py39-,py310,mypy}]", Block),
                (head, "[testenv:{py39-,py310-}{mypy,}]", Block),
                (head, "[testenv:{py39-,py310-,ci-}mypy]", Block),
                (
                    "[testenv]\n",
                    "[testenv:py39]\nskip_install = true\ncommands = {[testenv]commands}\n[testenv]\n",
                    Block,
                ),
                (
                    "[testenv]\n",
                    "[testenv:fix]\nskip_install = true\ncommands = {posargs}\n[testenv]\n",
                    Block,
                ),
                (head, "[testenv:{py39-,py310-}unit]", Block),
                (
                    mypy,
                    "[testenv:{py310-,py311-}mypy]\ndeps = mypy\ncommands = true\n",
                    Block,
                ),
                ("[testenv]\n", "[testenv]\nskip_install = true\n", Block),
                (
                    "[testenv]\n",
                    "[testenv:py39]\nskip_install = true\n[testenv]\n",
                    Block,
                ),
            ],
        );
        let words = "[tool.tox.env_run_base]\ncommands = [['bash', '-c', 'cd tests && pytest']]\n";
        let split = [("'cd tests && pytest'", "'cd', 'tests', '&&', 'pytest'")];
        assert_eq!(swap("pyproject.toml", words, &split), Block);
        let line_end = [("'cd tests && pytest'", "\"cd tests &&\\npytest\"")];
        assert_eq!(swap("pyproject.toml", words, &line_end), Block);
        let toml = "[tool.tox.env.typing]\ncommands = [['mypy', 'src']]\n\
                    [tool.tox.env_run_base]\ncommands = [['pytest', '-q']]\n\
                    [tool.poe.tasks.lint]\ncmd = 'ruff check'\nhelp = 'style'\n";
        check(
            "pyproject.toml",
            toml,
            &[
                ("'mypy', 'src'", "'mypy', '--strict', 'src'", Pass),
                ("help = 'style'", "help = 'code style'", Pass),
                ("'mypy', 'src'", "'true'", Warn),
                ("['pytest', '-q']", "['echo', \"x\\npytest -q\"]", Block),
                ("'pytest', '-q'", "'pytest', '-q', '-k', 'pay'", Block),
                ("'pytest', '-q'", "'-', 'pytest', '-q'", Block),
                ("[['pytest', '-q']]", "[]", Block),
                (
                    "[['pytest', '-q']]",
                    "[{replace = 'posargs', default = ['true']}]",
                    Block,
                ),
            ],
        );
    }
}
